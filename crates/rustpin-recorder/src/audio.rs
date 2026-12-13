use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tracing::warn;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_LOOPBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, WAVEFORMATEX, WAVE_FORMAT_PCM,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

pub const AUDIO_SAMPLE_RATE: u32 = 48_000;
pub const AUDIO_CHANNELS: u16 = 2;
pub const AUDIO_BITS_PER_SAMPLE: u16 = 16;

/// 录屏音频采集模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSource {
    None,
    System,
    Microphone,
    Both,
}

impl AudioSource {
    pub const ALL: [Self; 4] = [Self::None, Self::System, Self::Microphone, Self::Both];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "不录制声音",
            Self::System => "系统声音",
            Self::Microphone => "麦克风",
            Self::Both => "系统 + 麦克风",
        }
    }
}

/// 16-bit 立体声 PCM 饱和混音（写入 `dst`）。
pub fn mix_pcm16_into(dst: &mut [i16], src: &[i16]) {
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = (*d as i32 + s as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    }
}

const MAX_BUFFERED_SAMPLES: usize = AUDIO_SAMPLE_RATE as usize * AUDIO_CHANNELS as usize * 4;
const LOOPBACK_JITTER_HOLD_FRAMES: u64 = (AUDIO_SAMPLE_RATE as u64 * 20) / 1000;
const BOTH_SKEW_LIMIT_SAMPLES: usize = (AUDIO_SAMPLE_RATE as usize * AUDIO_CHANNELS as usize) / 5;
const BOTH_SKEW_KEEP_SAMPLES: usize = (AUDIO_SAMPLE_RATE as usize * AUDIO_CHANNELS as usize) / 10;

/// 计算回环静音阶段需要补齐的立体声帧数（基于真实流逝时间而非固定 sleep 假定值）。
fn compute_loopback_silence_frames(
    active_elapsed: Duration,
    emitted_frames: u64,
    got_any: bool,
    finalizing: bool,
) -> usize {
    let expected_frames =
        ((active_elapsed.as_nanos() * AUDIO_SAMPLE_RATE as u128) / 1_000_000_000) as u64;
    if finalizing {
        return expected_frames
            .saturating_sub(emitted_frames)
            .min(AUDIO_SAMPLE_RATE as u64) as usize;
    }
    if got_any {
        return 0;
    }
    let target_frames = expected_frames.saturating_sub(LOOPBACK_JITTER_HOLD_FRAMES);
    target_frames.saturating_sub(emitted_frames) as usize
}

fn drain_both_samples(
    sys_g: &mut VecDeque<i16>,
    mic_g: &mut VecDeque<i16>,
    flush_all: bool,
) -> Vec<i16> {
    let common = sys_g.len().min(mic_g.len()) & !1;
    let mut out = if common > 0 {
        let mut mixed: Vec<i16> = sys_g.drain(..common).collect();
        let mic_chunk: Vec<i16> = mic_g.drain(..common).collect();
        mix_pcm16_into(&mut mixed, &mic_chunk);
        mixed
    } else {
        Vec::new()
    };

    if flush_all {
        let sys_rem = sys_g.len() & !1;
        if sys_rem > 0 {
            out.extend(sys_g.drain(..sys_rem));
        }
        let mic_rem = mic_g.len() & !1;
        if mic_rem > 0 {
            out.extend(mic_g.drain(..mic_rem));
        }
        return out;
    }

    // 若某一轨异常断流且另一轨堆积超过 200ms，则释放超出 100ms 容限的音频，避免整路音频卡死或丢帧。
    if sys_g.len() > BOTH_SKEW_LIMIT_SAMPLES && mic_g.len() < 2 {
        let excess = (sys_g.len() - BOTH_SKEW_KEEP_SAMPLES) & !1;
        if excess > 0 {
            out.extend(sys_g.drain(..excess));
        }
    } else if mic_g.len() > BOTH_SKEW_LIMIT_SAMPLES && sys_g.len() < 2 {
        let excess = (mic_g.len() - BOTH_SKEW_KEEP_SAMPLES) & !1;
        if excess > 0 {
            out.extend(mic_g.drain(..excess));
        }
    }

    out
}

/// 基于 Windows 原生 WASAPI 的音频采集器，统一输出 48 kHz / 16-bit / 双声道 PCM。
pub struct AudioCapturer {
    armed: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    sys_buf: Arc<Mutex<VecDeque<i16>>>,
    mic_buf: Arc<Mutex<VecDeque<i16>>>,
    has_sys: bool,
    has_mic: bool,
    threads: Vec<JoinHandle<()>>,
}

impl AudioCapturer {
    pub fn start(source: AudioSource) -> Option<Self> {
        if source == AudioSource::None {
            return None;
        }
        let armed = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let sys_buf = Arc::new(Mutex::new(VecDeque::with_capacity(48_000)));
        let mic_buf = Arc::new(Mutex::new(VecDeque::with_capacity(48_000)));

        let want_sys = matches!(source, AudioSource::System | AudioSource::Both);
        let want_mic = matches!(source, AudioSource::Microphone | AudioSource::Both);

        let mut threads = Vec::new();
        let mut has_sys = false;
        let mut has_mic = false;

        if want_sys {
            let (tx, rx) = std::sync::mpsc::channel();
            let armed_c = Arc::clone(&armed);
            let stop_c = Arc::clone(&stop);
            let paused_c = Arc::clone(&paused);
            let buf_c = Arc::clone(&sys_buf);
            let handle = thread::spawn(move || {
                run_wasapi_loop(true, armed_c, stop_c, paused_c, buf_c, tx);
            });
            if rx.recv_timeout(Duration::from_secs(2)).unwrap_or(false) {
                has_sys = true;
                threads.push(handle);
            } else {
                let _ = handle.join();
            }
        }

        if want_mic {
            let (tx, rx) = std::sync::mpsc::channel();
            let armed_c = Arc::clone(&armed);
            let stop_c = Arc::clone(&stop);
            let paused_c = Arc::clone(&paused);
            let buf_c = Arc::clone(&mic_buf);
            let handle = thread::spawn(move || {
                run_wasapi_loop(false, armed_c, stop_c, paused_c, buf_c, tx);
            });
            if rx.recv_timeout(Duration::from_secs(2)).unwrap_or(false) {
                has_mic = true;
                threads.push(handle);
            } else {
                let _ = handle.join();
            }
        }

        if !has_sys && !has_mic {
            stop.store(true, Ordering::Relaxed);
            return None;
        }

        // 待全部启用的音频通道均初始化就绪后再统一起跑，防止双轨时间线错位。
        armed.store(true, Ordering::Release);

        Some(Self {
            armed,
            stop,
            paused,
            sys_buf,
            mic_buf,
            has_sys,
            has_mic,
            threads,
        })
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    fn take_pcm_bytes(&self, flush_all: bool) -> Vec<u8> {
        let mut out_samples: Vec<i16> = match (self.has_sys, self.has_mic) {
            (true, false) => drain_all(&self.sys_buf),
            (false, true) => drain_all(&self.mic_buf),
            (true, true) => {
                let (mut sys_g, mut mic_g) = (
                    self.sys_buf.lock().unwrap_or_else(|e| e.into_inner()),
                    self.mic_buf.lock().unwrap_or_else(|e| e.into_inner()),
                );
                drain_both_samples(&mut sys_g, &mut mic_g, flush_all)
            }
            (false, false) => Vec::new(),
        };
        if !out_samples.len().is_multiple_of(2) {
            out_samples.pop();
        }
        let mut bytes = Vec::with_capacity(out_samples.len() * 2);
        for s in out_samples {
            bytes.extend_from_slice(&s.to_le_bytes());
        }
        bytes
    }

    /// 取出已采集并完成混音的 16-bit 立体声 PCM 字节流（长度恒为 4 的整数倍）。
    pub fn drain_pcm_bytes(&self) -> Vec<u8> {
        self.take_pcm_bytes(false)
    }

    /// 停止全部采集线程并排空所有剩余尾包。
    pub fn stop_and_drain(mut self) -> Vec<u8> {
        self.stop.store(true, Ordering::Relaxed);
        for h in self.threads.drain(..) {
            let _ = h.join();
        }
        self.take_pcm_bytes(true)
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for h in self.threads.drain(..) {
            let _ = h.join();
        }
    }
}

impl Drop for AudioCapturer {
    fn drop(&mut self) {
        let _ = self.armed.load(Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
        for h in self.threads.drain(..) {
            let _ = h.join();
        }
    }
}

fn drain_all(buf: &Mutex<VecDeque<i16>>) -> Vec<i16> {
    let mut g = buf.lock().unwrap_or_else(|e| e.into_inner());
    let even_len = g.len() & !1;
    g.drain(..even_len).collect()
}

fn push_samples(buf: &Mutex<VecDeque<i16>>, samples: &[i16]) {
    let mut g = buf.lock().unwrap_or_else(|e| e.into_inner());
    if g.len() + samples.len() > MAX_BUFFERED_SAMPLES {
        let drop_n = (g.len() + samples.len() - MAX_BUFFERED_SAMPLES) & !1;
        let actual = drop_n.min(g.len());
        g.drain(..actual);
    }
    g.extend(samples.iter().copied());
}

fn push_silence_frames(buf: &Mutex<VecDeque<i16>>, frames: usize) {
    if frames == 0 {
        return;
    }
    let zeros = vec![0i16; frames * AUDIO_CHANNELS as usize];
    push_samples(buf, &zeros);
}

fn run_wasapi_loop(
    loopback: bool,
    armed: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    out_buf: Arc<Mutex<VecDeque<i16>>>,
    ready_tx: std::sync::mpsc::Sender<bool>,
) {
    unsafe {
        let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let init_res = init_wasapi_client(loopback);
        let Ok((client, capture)) = init_res else {
            let _ = ready_tx.send(false);
            if com_ok {
                CoUninitialize();
            }
            return;
        };

        let _ = ready_tx.send(true);
        let mut was_armed = false;
        let mut last_tick = Instant::now();
        let mut active_elapsed = Duration::ZERO;
        let mut emitted_frames: u64 = 0;

        while !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(10));
            let now = Instant::now();
            let is_armed = armed.load(Ordering::Acquire);
            if !is_armed {
                last_tick = now;
                drain_discard_packets(&capture);
                continue;
            }
            if !was_armed {
                was_armed = true;
                last_tick = now;
                active_elapsed = Duration::ZERO;
                emitted_frames = 0;
                drain_discard_packets(&capture);
                continue;
            }

            let dt = now.saturating_duration_since(last_tick);
            last_tick = now;

            let is_paused = paused.load(Ordering::Relaxed);
            if !is_paused {
                active_elapsed += dt;
            }

            let mut got_any = false;
            loop {
                let Ok(packet_frames) = capture.GetNextPacketSize() else {
                    break;
                };
                if packet_frames == 0 {
                    break;
                }
                let mut data_ptr: *mut u8 = std::ptr::null_mut();
                let mut num_frames: u32 = 0;
                let mut flags: u32 = 0;
                if capture
                    .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                    .is_err()
                {
                    break;
                }
                if num_frames > 0 && !is_paused {
                    got_any = true;
                    emitted_frames += num_frames as u64;
                    let sample_count = num_frames as usize * AUDIO_CHANNELS as usize;
                    if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data_ptr.is_null() {
                        push_silence_frames(&out_buf, num_frames as usize);
                    } else {
                        let raw = std::slice::from_raw_parts(data_ptr, sample_count * 2);
                        let mut pcm = Vec::with_capacity(sample_count);
                        for ch in raw.as_chunks::<2>().0 {
                            pcm.push(i16::from_le_bytes(*ch));
                        }
                        push_samples(&out_buf, &pcm);
                    }
                }
                let _ = capture.ReleaseBuffer(num_frames);
            }

            if loopback && !is_paused {
                let pad_frames =
                    compute_loopback_silence_frames(active_elapsed, emitted_frames, got_any, false);
                if pad_frames > 0 {
                    push_silence_frames(&out_buf, pad_frames);
                    emitted_frames += pad_frames as u64;
                }
            }
        }

        if loopback && was_armed && !paused.load(Ordering::Relaxed) {
            let tail_frames =
                compute_loopback_silence_frames(active_elapsed, emitted_frames, false, true);
            push_silence_frames(&out_buf, tail_frames);
        }

        let _ = client.Stop();
        drop(capture);
        drop(client);
        if com_ok {
            CoUninitialize();
        }
    }
}

unsafe fn drain_discard_packets(capture: &IAudioCaptureClient) {
    loop {
        let Ok(packet_frames) = capture.GetNextPacketSize() else {
            break;
        };
        if packet_frames == 0 {
            break;
        }
        let mut data_ptr: *mut u8 = std::ptr::null_mut();
        let mut num_frames: u32 = 0;
        let mut flags: u32 = 0;
        if capture
            .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
            .is_err()
        {
            break;
        }
        let _ = capture.ReleaseBuffer(num_frames);
    }
}

unsafe fn init_wasapi_client(
    loopback: bool,
) -> windows::core::Result<(IAudioClient, IAudioCaptureClient)> {
    let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let flow = if loopback { eRender } else { eCapture };
    let device = enumerator.GetDefaultAudioEndpoint(flow, eConsole)?;
    let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;

    let block_align = AUDIO_CHANNELS * (AUDIO_BITS_PER_SAMPLE / 8);
    let wf = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: AUDIO_CHANNELS,
        nSamplesPerSec: AUDIO_SAMPLE_RATE,
        nAvgBytesPerSec: AUDIO_SAMPLE_RATE * block_align as u32,
        nBlockAlign: block_align,
        wBitsPerSample: AUDIO_BITS_PER_SAMPLE,
        cbSize: 0,
    };

    let mut flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    if loopback {
        flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
    }

    // 100ms 共享缓冲（单位：100ns）
    if let Err(err) = client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 1_000_000, 0, &wf, None) {
        warn!(loopback, "WASAPI audio client init failed: {err}");
        return Err(err);
    }
    let capture: IAudioCaptureClient = client.GetService()?;
    client.Start()?;
    Ok((client, capture))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_pcm16_clamps_without_overflow() {
        let mut dst = [20_000i16, -25_000, 1000, -500];
        let src = [20_000i16, -20_000, 500, 500];
        mix_pcm16_into(&mut dst, &src);
        assert_eq!(dst, [i16::MAX, i16::MIN, 1500, 0]);
    }

    #[test]
    fn loopback_silence_tracks_wall_clock_without_sleep_drift() {
        // 模拟 Windows 15.6ms 定时唤醒（10 次循环共 156ms），累计静音帧应随真实时间增长而非固定 10ms
        let mut emitted: u64 = 0;
        let step = Duration::from_micros(15_600);
        let mut elapsed = Duration::ZERO;
        for _ in 0..10 {
            elapsed += step;
            let pad = compute_loopback_silence_frames(elapsed, emitted, false, false);
            emitted += pad as u64;
        }
        let tail = compute_loopback_silence_frames(elapsed, emitted, false, true);
        emitted += tail as u64;
        let expected_total =
            (elapsed.as_nanos() * AUDIO_SAMPLE_RATE as u128 / 1_000_000_000) as u64;
        assert_eq!(emitted, expected_total);

        // 有真实音频到达时，不插入多余静音帧
        assert_eq!(
            compute_loopback_silence_frames(Duration::from_millis(100), 4000, true, false),
            0
        );
    }

    #[test]
    fn drain_both_handles_normal_mix_skew_and_final_flush() {
        let mut sys = VecDeque::from(vec![100i16, 200, 300, 400]);
        let mut mic = VecDeque::from(vec![10i16, 20, 30, 40, 50, 60]);
        let mixed = drain_both_samples(&mut sys, &mut mic, false);
        assert_eq!(mixed, vec![110, 220, 330, 440]);
        assert!(sys.is_empty());
        assert_eq!(mic.len(), 2);

        // 尾包排空应保留未配对轨道的剩余音频
        let tail = drain_both_samples(&mut sys, &mut mic, true);
        assert_eq!(tail, vec![50, 60]);
        assert!(mic.is_empty());

        // 一轨极端滞后超过 200ms 容限时，应释放超出 100ms 的缓冲避免丢音
        let mut sys_only = VecDeque::from(vec![7i16; BOTH_SKEW_LIMIT_SAMPLES + 200]);
        let mut empty_mic = VecDeque::new();
        let drained = drain_both_samples(&mut sys_only, &mut empty_mic, false);
        assert_eq!(
            drained.len(),
            BOTH_SKEW_LIMIT_SAMPLES + 200 - BOTH_SKEW_KEEP_SAMPLES
        );
        assert_eq!(sys_only.len(), BOTH_SKEW_KEEP_SAMPLES);
    }
}

pub mod library;
pub mod lyrics;
pub mod palette;

use crate::models::{PlaybackStatus, PlayerSnapshot, QueueItem, RepeatMode, Track};
use crate::services::LogService;
use chrono::Utc;
use rand::seq::SliceRandom;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[cfg(feature = "audio")]
use std::sync::mpsc::{self, Sender};

#[derive(Clone)]
pub struct PlaybackQueue {
    items: Vec<QueueItem>,
    current_index: Option<usize>,
}

impl PlaybackQueue {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            current_index: None,
        }
    }

    pub fn items(&self) -> &[QueueItem] {
        &self.items
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current_index
    }

    pub fn current(&self) -> Option<&Track> {
        self.current_index
            .and_then(|idx| self.items.get(idx))
            .map(|q| &q.track)
    }

    pub fn set_tracks(&mut self, tracks: Vec<Track>, start_index: usize) {
        self.items = tracks
            .into_iter()
            .map(|track| QueueItem {
                id: Uuid::new_v4().to_string(),
                track,
                added_at: Utc::now(),
            })
            .collect();
        self.current_index = if self.items.is_empty() {
            None
        } else {
            Some(start_index.min(self.items.len() - 1))
        };
    }

    pub fn enqueue(&mut self, track: Track) {
        let was_empty = self.items.is_empty();
        self.items.push(QueueItem {
            id: Uuid::new_v4().to_string(),
            track,
            added_at: Utc::now(),
        });
        if was_empty {
            self.current_index = Some(0);
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        self.items.remove(index);
        self.current_index = match self.current_index {
            None => None,
            Some(_) if self.items.is_empty() => None,
            Some(cur) if index < cur => Some(cur - 1),
            Some(cur) if cur >= self.items.len() => Some(self.items.len() - 1),
            Some(cur) => Some(cur),
        };
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = None;
    }

    pub fn shuffle_remaining(&mut self) {
        if self.items.len() <= 2 {
            return;
        }
        let mut rng = rand::thread_rng();
        if let Some(cur) = self.current_index {
            let current = self.items.remove(cur);
            self.items.shuffle(&mut rng);
            self.items.insert(0, current);
            self.current_index = Some(0);
        } else {
            self.items.shuffle(&mut rng);
        }
    }

    pub fn advance(&mut self, repeat: RepeatMode, shuffle: bool) -> Option<&Track> {
        if self.items.is_empty() {
            return None;
        }
        if repeat == RepeatMode::One {
            return self.current();
        }
        let len = self.items.len();
        let next = if shuffle && len > 1 {
            let cur = self.current_index.unwrap_or(0);
            let mut rng = rand::thread_rng();
            use rand::Rng;
            let offset = rng.gen_range(1..len);
            (cur + offset) % len
        } else {
            match self.current_index {
                None => 0,
                Some(i) if i + 1 < len => i + 1,
                Some(_) if repeat == RepeatMode::All => 0,
                Some(_) => return None,
            }
        };
        self.current_index = Some(next);
        self.current()
    }

    pub fn previous(&mut self) -> Option<&Track> {
        if self.items.is_empty() {
            return None;
        }
        let prev = match self.current_index {
            None => 0,
            Some(0) => self.items.len() - 1,
            Some(i) => i - 1,
        };
        self.current_index = Some(prev);
        self.current()
    }
}

impl Default for PlaybackQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "audio")]
enum AudioCmd {
    Play(String, f64),
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
}

struct PlayerInner {
    status: PlaybackStatus,
    queue: PlaybackQueue,
    position_secs: f64,
    duration_secs: f64,
    volume: f32,
    muted: bool,
    shuffle: bool,
    repeat: RepeatMode,
    error_message: Option<String>,
    last_tick: std::time::Instant,
}

#[derive(Clone)]
pub struct MusicPlayerService {
    inner: Arc<Mutex<PlayerInner>>,
    #[cfg(feature = "audio")]
    tx: Option<Sender<AudioCmd>>,
    log: LogService,
}

impl MusicPlayerService {
    pub fn new(log: LogService) -> Self {
        let inner = Arc::new(Mutex::new(PlayerInner {
            status: PlaybackStatus::Stopped,
            queue: PlaybackQueue::new(),
            position_secs: 0.0,
            duration_secs: 0.0,
            volume: 0.75,
            muted: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            error_message: None,
            last_tick: std::time::Instant::now(),
        }));

        #[cfg(feature = "audio")]
        let tx = {
            let (tx, rx) = mpsc::channel::<AudioCmd>();
            let state_ref = inner.clone();
            let log_ref = log.clone();
            std::thread::Builder::new()
                .name("axepower-audio".to_string())
                .spawn(move || audio_worker(rx, state_ref, log_ref))
                .ok()
                .map(|_| tx)
        };

        Self {
            inner,
            #[cfg(feature = "audio")]
            tx,
            log,
        }
    }

    pub fn snapshot(&self) -> PlayerSnapshot {
        let Ok(mut g) = self.inner.lock() else {
            return PlayerSnapshot::default();
        };
        if g.status == PlaybackStatus::Playing {
            let dt = g.last_tick.elapsed().as_secs_f64();
            g.last_tick = std::time::Instant::now();
            g.position_secs = (g.position_secs + dt).min(g.duration_secs.max(g.position_secs + dt));
        } else {
            g.last_tick = std::time::Instant::now();
        }
        PlayerSnapshot {
            status: g.status,
            current_track: g.queue.current().cloned(),
            position_secs: g.position_secs,
            duration_secs: g.duration_secs,
            volume: g.volume,
            muted: g.muted,
            shuffle: g.shuffle,
            repeat: g.repeat,
            error_message: g.error_message.clone(),
            queue_len: g.queue.items().len(),
            queue_index: g.queue.current_index(),
        }
    }

    pub fn queue_items(&self) -> Vec<QueueItem> {
        self.inner
            .lock()
            .map(|g| g.queue.items().to_vec())
            .unwrap_or_default()
    }

    pub fn play_tracks(&self, tracks: Vec<Track>, start_index: usize) {
        let track = {
            let Ok(mut g) = self.inner.lock() else { return };
            g.queue.set_tracks(tracks, start_index);
            g.queue.current().cloned()
        };
        if let Some(t) = track {
            self.start_track(t);
        }
    }

    pub fn enqueue(&self, track: Track) {
        let should_play = {
            let Ok(mut g) = self.inner.lock() else { return };
            let empty = g.queue.items().is_empty();
            g.queue.enqueue(track);
            empty
        };
        if should_play {
            let cur = self.inner.lock().ok().and_then(|g| g.queue.current().cloned());
            if let Some(t) = cur {
                self.start_track(t);
            }
        }
    }

    pub fn play_index(&self, index: usize) {
        let track = {
            let Ok(mut g) = self.inner.lock() else { return };
            if index < g.queue.items().len() {
                g.queue.current_index = Some(index);
                g.queue.current().cloned()
            } else {
                None
            }
        };
        if let Some(t) = track {
            self.start_track(t);
        }
    }

    fn start_track(&self, track: Track) {
        if let Ok(mut g) = self.inner.lock() {
            g.status = PlaybackStatus::Playing;
            g.position_secs = 0.0;
            g.duration_secs = track.duration_secs.max(0.0);
            g.error_message = None;
            g.last_tick = std::time::Instant::now();
        }
        self.log.info("Music", format!("Playing: {} — {}", track.artist, track.title));
        #[cfg(feature = "audio")]
        if let Some(ref tx) = self.tx {
            let _ = tx.send(AudioCmd::Play(track.path_or_url, 0.0));
        }
    }

    pub fn toggle_play_pause(&self) {
        let action = {
            let Ok(mut g) = self.inner.lock() else { return };
            match g.status {
                PlaybackStatus::Playing => {
                    g.status = PlaybackStatus::Paused;
                    Some(false)
                }
                PlaybackStatus::Paused => {
                    g.status = PlaybackStatus::Playing;
                    g.last_tick = std::time::Instant::now();
                    Some(true)
                }
                PlaybackStatus::Stopped | PlaybackStatus::Error => {
                    if let Some(t) = g.queue.current().cloned() {
                        drop(g);
                        self.start_track(t);
                    }
                    None
                }
                PlaybackStatus::Loading => None,
            }
        };
        #[cfg(feature = "audio")]
        if let (Some(is_resume), Some(ref tx)) = (action, &self.tx) {
            let _ = tx.send(if is_resume { AudioCmd::Resume } else { AudioCmd::Pause });
        }
        #[cfg(not(feature = "audio"))]
        let _ = action;
    }

    pub fn stop(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.status = PlaybackStatus::Stopped;
            g.position_secs = 0.0;
        }
        #[cfg(feature = "audio")]
        if let Some(ref tx) = self.tx {
            let _ = tx.send(AudioCmd::Stop);
        }
    }

    pub fn next(&self) {
        let next = {
            let Ok(mut g) = self.inner.lock() else { return };
            let (rep, shuf) = (g.repeat, g.shuffle);
            g.queue.advance(rep, shuf).cloned()
        };
        if let Some(t) = next {
            self.start_track(t);
        } else {
            self.stop();
        }
    }

    pub fn previous(&self) {
        let prev = {
            let Ok(mut g) = self.inner.lock() else { return };
            g.queue.previous().cloned()
        };
        if let Some(t) = prev {
            self.start_track(t);
        }
    }

    pub fn seek(&self, seconds: f64) {
        let path_opt = {
            let Ok(mut g) = self.inner.lock() else { return };
            g.position_secs = seconds.clamp(0.0, g.duration_secs.max(seconds));
            g.last_tick = std::time::Instant::now();
            g.queue.current().map(|t| t.path_or_url.clone())
        };
        #[cfg(feature = "audio")]
        if let (Some(p), Some(ref tx)) = (path_opt, &self.tx) {
            let _ = tx.send(AudioCmd::Play(p, seconds));
        }
        #[cfg(not(feature = "audio"))]
        let _ = path_opt;
    }

    pub fn set_volume(&self, volume: f32) {
        let clamped = volume.clamp(0.0, 1.0);
        if let Ok(mut g) = self.inner.lock() {
            g.volume = clamped;
            if clamped > 0.0 {
                g.muted = false;
            }
        }
        #[cfg(feature = "audio")]
        if let Some(ref tx) = self.tx {
            let _ = tx.send(AudioCmd::SetVolume(clamped));
        }
    }

    pub fn toggle_mute(&self) {
        let effective = {
            let Ok(mut g) = self.inner.lock() else { return };
            g.muted = !g.muted;
            if g.muted { 0.0 } else { g.volume }
        };
        #[cfg(feature = "audio")]
        if let Some(ref tx) = self.tx {
            let _ = tx.send(AudioCmd::SetVolume(effective));
        }
        #[cfg(not(feature = "audio"))]
        let _ = effective;
    }

    pub fn toggle_shuffle(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.shuffle = !g.shuffle;
            if g.shuffle {
                g.queue.shuffle_remaining();
            }
        }
    }

    pub fn cycle_repeat(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.repeat = match g.repeat {
                RepeatMode::Off => RepeatMode::All,
                RepeatMode::All => RepeatMode::One,
                RepeatMode::One => RepeatMode::Off,
            };
        }
    }

    pub fn clear_queue(&self) {
        self.stop();
        if let Ok(mut g) = self.inner.lock() {
            g.queue.clear();
        }
    }
}

#[cfg(feature = "audio")]
fn audio_worker(
    rx: std::sync::mpsc::Receiver<AudioCmd>,
    state: Arc<Mutex<PlayerInner>>,
    log: LogService,
) {
    use std::fs::File;
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let mut _active_stream: Option<cpal::Stream> = None;
    let sample_buf: Arc<Mutex<std::collections::VecDeque<f32>>> =
        Arc::new(Mutex::new(std::collections::VecDeque::new()));
    let vol_ref = Arc::new(Mutex::new(0.75f32));
    let mut pending_play: Option<(String, f64)> = None;

    let init_output = |channels: u16, sample_rate: u32, buf: Arc<Mutex<std::collections::VecDeque<f32>>>, vol: Arc<Mutex<f32>>| -> Option<cpal::Stream> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = cpal::StreamConfig {
            channels,
            sample_rate: cpal::SampleRate(sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };
        let stream = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                let gain = vol.lock().map(|v| *v).unwrap_or(0.75);
                if let Ok(mut q) = buf.lock() {
                    for s in data.iter_mut() {
                        *s = q.pop_front().unwrap_or(0.0) * gain;
                    }
                }
            },
            |_| {},
            None,
        ).ok()?;
        let _ = stream.play();
        Some(stream)
    };

    loop {
        let cmd = if let Some((p, s)) = pending_play.take() {
            Ok(AudioCmd::Play(p, s))
        } else {
            rx.recv()
        };
        match cmd {
            Ok(AudioCmd::Play(path, start_secs)) => {
                let mut paused = false;
                _active_stream = None;
                if let Ok(mut q) = sample_buf.lock() {
                    q.clear();
                }
                if !std::path::Path::new(&path).is_file() {
                    continue;
                }
                let Ok(file) = File::open(&path) else {
                    log.warn("Music", format!("Cannot open audio file: {path}"));
                    continue;
                };
                let mss = MediaSourceStream::new(Box::new(file), Default::default());
                let mut hint = Hint::new();
                if let Some(ext) = std::path::Path::new(&path).extension().and_then(|e| e.to_str()) {
                    hint.with_extension(ext);
                }
                let probed = match symphonia::default::get_probe().format(
                    &hint,
                    mss,
                    &FormatOptions::default(),
                    &MetadataOptions::default(),
                ) {
                    Ok(p) => p,
                    Err(e) => {
                        if let Ok(mut g) = state.lock() {
                            g.error_message = Some(format!("Unsupported audio format: {e}"));
                        }
                        continue;
                    }
                };
                let mut format = probed.format;
                let Some((track_id, codec_params)) = format
                    .tracks()
                    .iter()
                    .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
                    .map(|t| (t.id, t.codec_params.clone()))
                else {
                    continue;
                };
                let channels = codec_params
                    .channels
                    .map(|c| c.count() as u16)
                    .unwrap_or(2);
                let sr = codec_params.sample_rate.unwrap_or(44100);
                if start_secs > 0.5 {
                    let _ = format.seek(
                        symphonia::core::formats::SeekMode::Coarse,
                        symphonia::core::formats::SeekTo::Time {
                            time: symphonia::core::units::Time::from(start_secs),
                            track_id: Some(track_id),
                        },
                    );
                }
                let Ok(mut decoder) = symphonia::default::get_codecs()
                    .make(&codec_params, &DecoderOptions::default())
                else {
                    continue;
                };
                let cur_vol = state
                    .lock()
                    .map(|g| if g.muted { 0.0 } else { g.volume })
                    .unwrap_or(0.75);
                if let Ok(mut v) = vol_ref.lock() {
                    *v = cur_vol;
                }
                _active_stream = init_output(channels, sr, sample_buf.clone(), vol_ref.clone());

                'decode: loop {
                    while let Ok(inner_cmd) = rx.try_recv() {
                        match inner_cmd {
                            AudioCmd::Pause => paused = true,
                            AudioCmd::Resume => paused = false,
                            AudioCmd::SetVolume(v) => {
                                if let Ok(mut vg) = vol_ref.lock() {
                                    *vg = v;
                                }
                            }
                            AudioCmd::Stop => {
                                _active_stream = None;
                                if let Ok(mut q) = sample_buf.lock() {
                                    q.clear();
                                }
                                break 'decode;
                            }
                            AudioCmd::Play(next_p, next_s) => {
                                _active_stream = None;
                                pending_play = Some((next_p, next_s));
                                break 'decode;
                            }
                        }
                    }
                    if paused {
                        std::thread::sleep(std::time::Duration::from_millis(40));
                        continue;
                    }
                    if sample_buf.lock().map(|q| q.len()).unwrap_or(0) > sr as usize * channels as usize * 2 {
                        std::thread::sleep(std::time::Duration::from_millis(25));
                        continue;
                    }
                    match format.next_packet() {
                        Ok(packet) => {
                            if packet.track_id() != track_id {
                                continue;
                            }
                            if let Ok(decoded) = decoder.decode(&packet) {
                                let mut sbuf = SampleBuffer::<f32>::new(
                                    decoded.capacity() as u64,
                                    *decoded.spec(),
                                );
                                sbuf.copy_interleaved_ref(decoded);
                                if let Ok(mut q) = sample_buf.lock() {
                                    q.extend(sbuf.samples().iter().copied());
                                }
                            }
                        }
                        Err(_) => break 'decode,
                    }
                }
            }
            Ok(AudioCmd::Pause) | Ok(AudioCmd::Resume) => {}
            Ok(AudioCmd::Stop) => {
                _active_stream = None;
                if let Ok(mut q) = sample_buf.lock() {
                    q.clear();
                }
            }
            Ok(AudioCmd::SetVolume(v)) => {
                if let Ok(mut vg) = vol_ref.lock() {
                    *vg = v;
                }
            }
            Err(_) => break,
        }
    }
}

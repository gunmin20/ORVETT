//! Device-independent mono mixer for short PCM sound effects.
use std::{
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
pub const SAMPLE_RATE: u32 = 48000;
#[derive(Clone, Debug)]
pub struct AudioClip {
    samples: Arc<[f32]>,
    rate: u32,
}
impl AudioClip {
    pub fn new(samples: Vec<f32>, rate: u32) -> Option<Self> {
        if samples.is_empty()
            || samples.len() > 8_000_000
            || rate == 0
            || rate > 384000
            || samples.iter().any(|x| !x.is_finite())
        {
            return None;
        }
        Some(Self {
            samples: samples.into(),
            rate,
        })
    }
    pub fn wav(bytes: &[u8]) -> Result<Self, hound::Error> {
        let mut r = hound::WavReader::new(Cursor::new(bytes))?;
        let spec = r.spec();
        if !(1..=2).contains(&spec.channels) || spec.bits_per_sample != 16 || r.len() > 8_000_000 {
            return Err(hound::Error::Unsupported);
        }
        let mut samples = Vec::new();
        let mut sum = 0.;
        for (n, x) in r.samples::<i16>().enumerate() {
            sum += f32::from(x?) / 32768.;
            if (n + 1) % spec.channels as usize == 0 {
                samples.push(sum / spec.channels as f32);
                sum = 0.;
            }
        }
        Self::new(samples, spec.sample_rate).ok_or(hound::Error::Unsupported)
    }
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
}
pub fn write_wav(path: impl AsRef<std::path::Path>, mono: &[f32]) -> Result<(), hound::Error> {
    let mut w = hound::WavWriter::create(
        path,
        hound::WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for &x in mono {
        w.write_sample((x.clamp(-1., 1.) * 32767.) as i16)?;
    }
    w.finalize()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioBus {
    Master,
    Music,
    Sfx,
    Ui,
}
#[derive(Clone, Copy, Debug)]
pub struct AudioSettings {
    pub limit: usize,
    pub muted: bool,
    pub gains: [f32; 4],
}
impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            limit: 32,
            muted: false,
            gains: [1.; 4],
        }
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct AudioListener {
    pub position: [f32; 2],
}
#[derive(Clone)]
pub struct AudioSource {
    pub clip: AudioClip,
    pub bus: AudioBus,
    pub volume: f32,
    pub looping: bool,
    pub position: Option<[f32; 2]>,
}
impl AudioSource {
    pub fn new(clip: AudioClip) -> Self {
        Self {
            clip,
            bus: AudioBus::Sfx,
            volume: 1.,
            looping: false,
            position: None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AudioHandle(u64);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AudioState {
    Playing,
    Paused,
    Stopped,
}
struct Voice {
    source: AudioSource,
    id: AudioHandle,
    paused: bool,
    phase: u64,
}
#[derive(Default)]
pub struct AudioEngine {
    pub settings: AudioSettings,
    pub listener: AudioListener,
    voices: Vec<Voice>,
    finished: Vec<AudioHandle>,
}
fn gain(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0., 1.) } else { 0. }
}
impl AudioEngine {
    pub fn play(&mut self, source: AudioSource) -> Option<AudioHandle> {
        if self.voices.len() >= self.settings.limit {
            return None;
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = AudioHandle(NEXT.fetch_add(1, Ordering::Relaxed));
        self.voices.push(Voice {
            source,
            id,
            paused: false,
            phase: 0,
        });
        Some(id)
    }
    fn voice(&mut self, h: AudioHandle) -> Option<&mut Voice> {
        self.voices.iter_mut().find(|v| v.id == h)
    }
    pub fn set_volume(&mut self, h: AudioHandle, x: f32) {
        if let Some(v) = self.voice(h) {
            v.source.volume = gain(x)
        }
    }
    pub fn set_bus(&mut self, b: AudioBus, x: f32) {
        self.settings.gains[b as usize] = gain(x)
    }
    pub fn pause(&mut self, h: AudioHandle) {
        if let Some(v) = self.voice(h) {
            v.paused = true
        }
    }
    pub fn resume(&mut self, h: AudioHandle) {
        if let Some(v) = self.voice(h) {
            v.paused = false
        }
    }
    pub fn stop(&mut self, h: AudioHandle) {
        self.voices.retain(|v| v.id != h)
    }
    pub fn state(&self, h: AudioHandle) -> AudioState {
        match self.voices.iter().find(|v| v.id == h) {
            None => AudioState::Stopped,
            Some(v) if v.paused => AudioState::Paused,
            _ => AudioState::Playing,
        }
    }
    pub fn completed(&mut self) -> impl Iterator<Item = AudioHandle> + '_ {
        self.finished.drain(..)
    }
    /// Mix one block. Completion events are valid until the next block.
    pub fn mix(&mut self, out: &mut [f32]) {
        out.fill(0.);
        self.finished.clear();
        let master = if self.settings.muted {
            0.
        } else {
            gain(self.settings.gains[0])
        };
        self.voices.retain_mut(|v| {
            if v.paused {
                return true;
            }
            let s = &v.source;
            let bus = if s.bus == AudioBus::Master {
                1.
            } else {
                gain(self.settings.gains[s.bus as usize])
            };
            let attenuation = s.position.map_or(1., |[x, y]| {
                let [a, b] = self.listener.position;
                gain(1. / (1. + (x - a).hypot(y - b)))
            });
            let level = master * bus * gain(s.volume) * attenuation;
            let end = s.clip.samples.len() as u64 * u64::from(SAMPLE_RATE);
            for sample in out.iter_mut() {
                *sample += s.clip.samples[(v.phase / u64::from(SAMPLE_RATE)) as usize]
                    .clamp(-1., 1.)
                    * level;
                v.phase += u64::from(s.clip.rate);
                if v.phase >= end {
                    if !s.looping {
                        self.finished.push(v.id);
                        return false;
                    }
                    v.phase %= end;
                }
            }
            true
        });
        for sample in out {
            *sample = sample.clamp(-1., 1.);
        }
    }
}
/// Optional ffplay sink. A slow or unavailable device never stalls simulation.
pub struct AudioOutput {
    child: std::process::Child,
    tx: std::sync::mpsc::SyncSender<[f32; 800]>,
}
impl AudioOutput {
    pub fn open() -> std::io::Result<Self> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut child = Command::new("ffplay")
            .args([
                "-loglevel",
                "error",
                "-nodisp",
                "-autoexit",
                "-f",
                "f32le",
                "-ar",
                "48000",
                "-ac",
                "1",
                "-i",
                "pipe:0",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        let mut pipe = child.stdin.take().unwrap();
        let (tx, rx) = std::sync::mpsc::sync_channel::<[f32; 800]>(6);
        let spawn = std::thread::Builder::new()
            .name("orvett-output".into())
            .spawn(move || {
                let mut bytes = [0; 3200];
                for block in rx {
                    for (chunk, v) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(block) {
                        *chunk = v.to_le_bytes();
                    }
                    if pipe.write_all(&bytes).is_err() {
                        break;
                    }
                }
            });
        if let Err(e) = spawn {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        Ok(Self { child, tx })
    }
    pub fn submit(&self, block: [f32; 800]) -> bool {
        self.tx.try_send(block).is_ok()
    }
}
impl Drop for AudioOutput {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gain_pause_limit_loop_and_completion() {
        let mut m = AudioEngine::default();
        m.settings.limit = 1;
        m.set_bus(AudioBus::Master, 0.5);
        m.set_bus(AudioBus::Sfx, 0.5);
        let mut source = AudioSource::new(AudioClip::new(vec![1., -1.], 24000).unwrap());
        let h = m.play(source.clone()).unwrap();
        assert!(m.play(source.clone()).is_none());
        m.pause(h);
        let mut buf = [1.; 4];
        m.mix(&mut buf);
        assert_eq!(buf, [0.; 4]);
        m.resume(h);
        m.set_volume(h, 0.5);
        m.mix(&mut buf);
        assert_eq!(buf, [0.125, 0.125, -0.125, -0.125]);
        assert_eq!(m.completed().collect::<Vec<_>>(), [h]);
        assert_eq!(m.state(h), AudioState::Stopped);
        source.looping = true;
        let id = m.play(source).unwrap();
        m.settings.muted = true;
        m.mix(&mut buf);
        assert_eq!(buf, [0.; 4]);
        assert_eq!(m.state(id), AudioState::Playing);
        m.stop(id);
        assert_eq!(m.state(id), AudioState::Stopped);
    }
    #[test]
    fn accepts_real_pcm_and_rejects_corruption() {
        let p = std::env::temp_dir().join(format!("orvett-{}.wav", std::process::id()));
        write_wav(&p, &[0.25, -0.25]).unwrap();
        let c = AudioClip::wav(&std::fs::read(&p).unwrap()).unwrap();
        assert!((c.samples()[0] - 0.25).abs() < 0.0001);
        std::fs::remove_file(p).unwrap();
        assert!(AudioClip::wav(b"oops").is_err());
    }
}

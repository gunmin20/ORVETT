use crate::Texture;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AnimationFrame {
    pub texture: Texture,
    pub ticks: u32,
}
#[derive(Clone, Debug)]
pub struct AnimationClip(Arc<[AnimationFrame]>);
impl AnimationClip {
    pub fn new(frames: Vec<AnimationFrame>) -> Option<Self> {
        (!frames.is_empty() && frames.iter().all(|f| f.ticks > 0)).then(|| Self(frames.into()))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playback {
    Once,
    Loop,
    PingPong,
}

/// Advance once per simulation tick. Speed is measured in hundredths.
#[derive(Clone, Debug)]
pub struct AnimationPlayer {
    clip: AnimationClip,
    mode: Playback,
    index: usize,
    elapsed: u64,
    reverse: bool,
    backward: bool,
    playing: bool,
    finished: bool,
    pub speed_percent: u16,
}
impl AnimationPlayer {
    pub fn new(clip: AnimationClip, mode: Playback) -> Self {
        Self {
            clip,
            mode,
            index: 0,
            elapsed: 0,
            reverse: false,
            backward: false,
            playing: true,
            finished: false,
            speed_percent: 100,
        }
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn frame(&self) -> &AnimationFrame {
        &self.clip.0[self.index]
    }
    pub fn finished(&self) -> bool {
        self.finished
    }
    pub fn pause(&mut self) {
        self.playing = false;
    }
    pub fn play(&mut self) {
        if self.finished {
            self.reset()
        }
        self.playing = true;
    }
    pub fn stop(&mut self) {
        self.pause();
        self.reset();
    }
    pub fn reset(&mut self) {
        self.backward = self.reverse;
        self.index = if self.reverse {
            self.clip.0.len() - 1
        } else {
            0
        };
        self.elapsed = 0;
        self.finished = false;
    }
    pub fn set_reverse(&mut self, reverse: bool) {
        self.reverse = reverse;
        self.reset();
    }
    pub fn tick(&mut self) {
        if !self.playing {
            return;
        }
        self.elapsed += u64::from(self.speed_percent);
        loop {
            let duration = u64::from(self.frame().ticks) * 100;
            if self.elapsed < duration {
                return;
            }
            self.elapsed -= duration;
            let last = self.clip.0.len() - 1;
            if self.index == if self.backward { 0 } else { last } {
                match self.mode {
                    Playback::Once => {
                        self.finished = true;
                        self.pause();
                        return;
                    }
                    Playback::Loop => {
                        self.index = last - self.index;
                        continue;
                    }
                    Playback::PingPong => {
                        self.backward = !self.backward;
                        if last == 0 {
                            continue;
                        }
                    }
                }
            }
            if self.backward {
                self.index -= 1
            } else {
                self.index += 1
            }
        }
    }
}
#[test]
fn unequal_frames_pause_speed_and_endpoints() {
    let image = Texture::rgba(1, 1, vec![255; 4]).unwrap();
    let clip = AnimationClip::new(
        [1, 2, 1]
            .map(|ticks| AnimationFrame {
                texture: image.clone(),
                ticks,
            })
            .into(),
    )
    .unwrap();
    let mut p = AnimationPlayer::new(clip.clone(), Playback::PingPong);
    let sequence: Vec<_> = (0..7)
        .map(|_| {
            let i = p.index();
            p.tick();
            i
        })
        .collect();
    assert_eq!(sequence, [0, 1, 1, 2, 1, 1, 0]);
    p.pause();
    p.tick();
    assert_eq!(p.index(), 1);
    p.stop();
    p.tick();
    assert_eq!(p.index(), 0);
    p.play();
    p.speed_percent = 50;
    p.tick();
    assert_eq!(p.index(), 0);
    p.tick();
    assert_eq!(p.index(), 1);
    let mut p = AnimationPlayer::new(clip.clone(), Playback::Once);
    p.set_reverse(true);
    p.speed_percent = 200;
    p.tick();
    assert_eq!(p.index(), 1);
    p.tick();
    assert!(p.finished());
    assert_eq!(p.index(), 0);
    p.play();
    assert_eq!(p.index(), 2);
    let mut p = AnimationPlayer::new(clip, Playback::Loop);
    p.speed_percent = 500;
    p.tick();
    assert_eq!(p.index(), 1);
}

use super::*;
pub struct Effects {
    clips: [AudioClip; 5],
    mixer: AudioEngine,
    previous: Option<State>,
    output: Option<AudioOutput>,
    pub plays: [usize; 5],
}
impl Effects {
    pub fn new() -> Self {
        Self {
            clips: sounds::cues(),
            mixer: AudioEngine::default(),
            previous: None,
            output: None,
            plays: [0; 5],
        }
    }
    pub fn connect(&mut self) {
        self.output = AudioOutput::open()
            .map_err(|e| eprintln!("Offline sound only: {e}"))
            .ok();
    }
    fn play(&mut self, n: usize) {
        let mut s = AudioSource::new(self.clips[n].clone());
        if n == 4 {
            s.bus = AudioBus::Ui;
        }
        if self.mixer.play(s).is_some() {
            self.plays[n] += 1;
        }
    }
    pub fn advance(&mut self, state: State, reset: bool) {
        if let Some(old) = self.previous {
            if old.paused != state.paused || reset {
                self.play(4);
            }
            for _ in old.count()..state.count() {
                self.play(1);
            }
            if state.count() == COUNT && old.count() != COUNT {
                self.play(2);
            }
            if state.won && !old.won {
                self.play(3);
            }
        } else {
            self.play(0);
        }
        self.previous = Some(state);
        let mut block = [0.; 800];
        self.mixer.mix(&mut block);
        if let Some(out) = &self.output {
            out.submit(block);
        }
    }
}
#[test]
fn replay_triggers_each_cue() {
    let (mut app, mut scene) = setup(WindowSize {
        width: 960,
        height: 540,
    })
    .unwrap();
    replay::play(&mut app, &mut scene, None).unwrap();
    app.world_mut()
        .resource_mut::<Input>()
        .unwrap()
        .press(KeyCode::KeyR);
    app.run_ticks(1).unwrap();
    assert_eq!(
        app.world().resource::<Effects>().unwrap().plays,
        [1, 12, 1, 1, 1]
    );
}

mod sounds;
use orvett::prelude::*;
fn main() {
    let mut m = AudioEngine::default();
    let id = m.play(AudioSource::new(sounds::cues()[0].clone())).unwrap();
    let mut block = [0.; 800];
    while m.state(id) == AudioState::Playing {
        m.mix(&mut block);
    }
    assert_eq!(m.completed().next(), Some(id));
}

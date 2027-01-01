mod sounds;
use orvett::prelude::*;
fn main() {
    let mut m = AudioEngine::default();
    m.set_bus(AudioBus::Ui, 0.4);
    for (clip, bus) in sounds::cues()
        .into_iter()
        .zip([AudioBus::Sfx, AudioBus::Ui])
    {
        let mut s = AudioSource::new(clip);
        s.bus = bus;
        m.play(s).unwrap();
    }
    let mut block = [0.; 800];
    m.mix(&mut block);
    println!(
        "peak {}",
        block.iter().copied().map(f32::abs).fold(0., f32::max)
    );
}

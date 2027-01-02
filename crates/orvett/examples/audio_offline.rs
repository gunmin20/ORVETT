mod sounds;
use orvett::prelude::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or("effects.wav".into());
    let mut mixer = AudioEngine::default();
    let mut output = Vec::new();
    for clip in sounds::cues() {
        mixer.play(AudioSource::new(clip)).unwrap();
        let mut samples = [0.; 24000];
        mixer.mix(&mut samples);
        output.extend(samples);
    }
    write_wav(&path, &output)?;
    let decoded = AudioClip::wav(&std::fs::read(path)?)?;
    assert_eq!(decoded.samples().len(), output.len());
    Ok(())
}

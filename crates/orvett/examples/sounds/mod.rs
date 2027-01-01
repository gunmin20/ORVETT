use orvett::prelude::*;
/// Five short decaying sweeps, generated locally without recorded material.
pub fn cues() -> [AudioClip; 5] {
    [
        (320., 820., 0.14),
        (1150., 1950., 0.09),
        (450., 1650., 0.27),
        (1700., 520., 0.4),
        (650., 230., 0.055),
    ]
    .map(|(start, end, length)| {
        let samples = (0..(length * SAMPLE_RATE as f32) as usize)
            .map(|n| {
                let t = n as f32 / SAMPLE_RATE as f32;
                let u = t / length;
                let phase = std::f32::consts::TAU * t * (start + 0.5 * (end - start) * u);
                phase.sin() * 0.35 * (t * 400.).min(1.) * (1. - u).powi(2)
            })
            .collect();
        AudioClip::new(samples, SAMPLE_RATE).unwrap()
    })
}

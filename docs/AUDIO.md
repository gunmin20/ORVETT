# Optional audio

Run `cargo run -p orvett --features audio --example audio_offline -- effects.wav` for five original synthetic sweeps. audio_basic checks completion and audio_mixer combines two buses. `cargo run -p orvett --features render,audio --example meadow` starts the game and attempts a local ffplay output pipe. The CLI must be installed separately on PATH for live sound. Absent or slow devices do not block gameplay. Scripted, smoke and test runs mix offline.

The pure Rust hound 3.5.1 codec (Apache-2.0) reads mono/stereo PCM16 WAV and writes PCM16 mono. The built-in mixer converts by nearest sample to 48 kHz mono, applies optional distance attenuation, source, bus and master gains, then clamps the sum. Clip storage is reference counted. Voice handles remain stopped after manual stop or natural completion. Drain completed() before the next mix. Muting consumes samples. Pausing preserves the playhead.

The default limit is 32 voices. The example submits 800 samples per 60 Hz simulation tick through a bounded queue. An unavailable sink or full queue can drop blocks. This experimental output path has no device selection or latency guarantee. Output terminates with the app. Windows and macOS device behavior has not been verified.

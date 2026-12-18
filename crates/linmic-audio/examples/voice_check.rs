//! Pipe raw 48 kHz mono signed 16-bit LE speech into this example.
//! No microphone access. No audio is saved.
use linmic_audio::voice::VoiceFilter;
use std::io::{self, Read};
fn main() {
    let mut bytes = Vec::new();
    io::stdin()
        .take(48000 * 2 * 30)
        .read_to_end(&mut bytes)
        .unwrap();
    let mut reference = vec![0i16; 48000];
    reference.extend(
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|x| i16::from_le_bytes(*x)),
    );
    assert!(reference.len() > 50400, "provide speech as s16le");
    reference.resize(reference.len().next_multiple_of(480) + 480, 0);
    let mut seed = 1u32;
    let noisy: Vec<_> = reference
        .iter()
        .map(|x| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            x.saturating_add(((seed >> 16) as i16) / 32)
        })
        .collect();
    for (label, mix) in [("off", 0.), ("natural", 0.85), ("strong", 1.)] {
        let mut audio = noisy.clone();
        let mut filter = VoiceFilter::default();
        for frame in audio.as_chunks_mut::<480>().0 {
            filter.process(frame, mix, false);
        }
        let delay = if mix == 0. { 0 } else { 480 };
        let aligned = &audio[delay..];
        let mut signal = 0.;
        let mut error = 0.;
        for (&s, &v) in reference.iter().zip(aligned).skip(48000) {
            signal += (s as f64).powi(2);
            error += (s as f64 - v as f64).powi(2);
        }
        let rms = (aligned[24000..48000]
            .iter()
            .map(|x| (*x as f64).powi(2))
            .sum::<f64>()
            / 24000.)
            .sqrt();
        println!(
            "{label}: pause {:.1} dBFS, speech-region SNR {:.1} dB",
            20. * (rms / 32768.).log10(),
            10. * (signal / error).log10()
        );
    }
}

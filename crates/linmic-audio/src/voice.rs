//! Mono 48 kHz, before gain and limiting, on the decoder thread only.
use nnnoiseless::DenoiseState;
const N: usize = DenoiseState::FRAME_SIZE;

#[derive(Default)]
pub struct VoiceFilter {
    state: Option<Box<DenoiseState<'static>>>,
    half: Option<[i16; N / 2]>,
    tail: Option<[i16; N / 2]>,
    envelope: f32,
    floor: f32,
    hold: u8,
    dry: Option<[f32; N]>,
}
impl VoiceFilter {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    // The first output is overlap from the previous frame. Keep the dry
    // path time-aligned as well, or partial suppression will comb-filter speech.
    fn block(&mut self, pcm: &mut [i16], mix: f32) {
        let input = std::array::from_fn(|i| pcm[i] as f32);
        let mut clean = [0.; N];
        let vad = self
            .state
            .get_or_insert_with(DenoiseState::new)
            .process_frame(&mut clean, &input);
        // Strong mode gently expands pauses. Start opening on the look-ahead
        // frame, then release slowly to protect consonants between syllables.
        // Track background power slowly on rises. A sudden onset can precede
        // the VAD by several frames. Hold through short unvoiced consonants.
        let power = input.iter().map(|x| x * x).sum::<f32>() / N as f32;
        if self.dry.is_none() {
            self.floor = power;
        }
        self.floor += (power - self.floor) * if power < self.floor { 0.2 } else { 0.005 };
        if vad > 0.78 || power > self.floor.max(100.) * 2.5 {
            self.hold = 16;
        } else {
            self.hold = self.hold.saturating_sub(1);
        }
        let target = if mix < 1. || self.hold > 0 {
            1.
        } else {
            0.12 + 0.88 * ((vad - 0.45) / 0.32).clamp(0., 1.)
        };
        let start = self.envelope;
        self.envelope += (target - start) * if target > start { 0.95 } else { 0.095 };

        if let Some(prev) = self.dry.replace(input) {
            for (i, ((s, wet), dry)) in pcm.iter_mut().zip(clean).zip(prev).enumerate() {
                let level = start + (self.envelope - start) * (i + 1) as f32 / N as f32;
                let wet_mix = mix.min(0.85);
                *s = (level * (wet * wet_mix + dry * (1. - wet_mix))).round() as i16;
            }
        } else {
            pcm.fill(0);
        }
    }

    pub fn process(&mut self, pcm: &mut [i16], mix: f32, silent: bool) {
        if silent || mix == 0. {
            if self.state.is_some() || self.half.is_some() {
                self.reset();
            }
            if silent {
                pcm.fill(0);
            }
            return;
        }
        if pcm.len() == N / 2 {
            if let Some(first) = self.half.take() {
                let mut pair = [0; N];
                pair[..N / 2].copy_from_slice(&first);
                pair[N / 2..].copy_from_slice(pcm);
                self.block(&mut pair, mix);
                pcm.copy_from_slice(&pair[..N / 2]);
                self.tail = Some(pair[N / 2..].try_into().unwrap());
            } else {
                self.half = Some(pcm[..].try_into().unwrap());
                pcm.copy_from_slice(&self.tail.take().unwrap_or([0; N / 2]));
            }
        } else {
            assert!(matches!(pcm.len(), 480 | 960));
            for block in pcm.as_chunks_mut::<N>().0 {
                self.block(block, mix);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn noise() -> Vec<i16> {
        let mut seed = 42u32;
        (0..48000)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ((seed >> 16) as i16) / 12
            })
            .collect()
    }
    #[test]
    fn steady_noise_attenuation_and_bypass() {
        let mut f = VoiceFilter::default();
        let input = noise();
        let mut output = input.clone();
        for c in output.as_chunks_mut::<N>().0 {
            f.process(c, 0., false);
        }
        assert_eq!(input, output);
        for c in output.as_chunks_mut::<N>().0 {
            f.process(c, 1., false);
        }
        let energy = |x: &[i16]| x[24000..].iter().map(|&s| (s as f64).powi(2)).sum::<f64>();
        let db = 10. * (energy(&input) / energy(&output)).log10();
        eprintln!("Synthetic noise reduction {db:.1} dB");
        assert!(db > 8.);
    }
    #[test]
    fn packetization_and_mute_boundaries() {
        let process = |size| {
            let mut f = VoiceFilter::default();
            let mut x = noise();
            for c in x.chunks_exact_mut(size) {
                f.process(c, 0.85, false);
            }
            let mut frame = vec![123; size];
            f.process(&mut frame, 0.85, true);
            assert!(frame.iter().all(|&v| v == 0));
            for _ in 0..4 {
                f.process(&mut frame, 0.85, false);
                assert!(frame.iter().all(|&v| v == 0));
            }
            x
        };
        let full = process(480);
        assert_eq!(full, process(960));
        assert_eq!(full[..47760], process(240)[240..]);
        assert!(full.iter().any(|&x| x != 0));
    }
}

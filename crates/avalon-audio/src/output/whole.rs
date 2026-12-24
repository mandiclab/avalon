//! Samples as whole numbers, which is what an output takes when nothing stands
//! between it and the song.

/// How a sample lies in the memory of the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Whole {
    /// Bits that are heard.
    pub bits: u32,
    /// Bytes each takes, the lowest first.
    pub bytes: usize,
}

/// From the finest: what fits into fewer bits is in more of them exactly.
pub const ALL: [Whole; 4] = [
    Whole { bits: 24, bytes: 4 },
    Whole { bits: 24, bytes: 3 },
    Whole { bits: 32, bytes: 4 },
    Whole { bits: 16, bytes: 2 },
];

pub struct Writer {
    kind: Whole,
    /// For the noise that a rounded sample gets.
    chance: u32,
}

impl Writer {
    pub fn new(kind: Whole) -> Self {
        Self {
            kind,
            chance: 0x9e37_79b9,
        }
    }

    /// A sample that is a whole number of so many bits comes out as that number.
    /// One that has to be rounded to 16 bits is, a little by chance, so that
    /// what is lost is a faint hiss and not a distortion.
    pub fn write(&mut self, samples: &[f32], out: &mut [u8]) {
        let Whole { bits, bytes } = self.kind;
        let most = f64::from(1_u32 << (bits - 1).min(31));
        for (sample, out) in samples.iter().zip(out.chunks_exact_mut(bytes)) {
            let mut value = f64::from(*sample) * most;
            if bits == 16 && value.fract() != 0.0 {
                value += self.random() - self.random();
            }
            let whole = value.round_ties_even().clamp(-most, most - 1.0) as i32;
            // The highest bits are what counts, wherever there are more.
            let left = whole << (bytes as u32 * 8 - bits);
            out.copy_from_slice(&left.to_le_bytes()[..bytes]);
        }
    }

    /// 0 to 1.
    fn random(&mut self) -> f64 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 17;
        self.chance ^= self.chance << 5;
        f64::from(self.chance) / f64::from(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn back(kind: Whole, bytes: &[u8]) -> Vec<i32> {
        bytes
            .chunks_exact(kind.bytes)
            .map(|one| {
                let mut four = [0; 4];
                four[4 - kind.bytes..].copy_from_slice(one);
                i32::from_le_bytes(four) >> (32 - kind.bits)
            })
            .collect()
    }

    #[test]
    fn every_sample_comes_out_as_it_was() {
        for from in [16_u32, 24] {
            let most = 1 << (from - 1);
            let numbers: Vec<i32> = (-most..most)
                .step_by(251)
                .chain([most - 1, -1, 0, 1])
                .collect();
            let samples: Vec<f32> = numbers
                .iter()
                .map(|&one| one as f32 / most as f32)
                .collect();
            for kind in ALL.into_iter().filter(|kind| kind.bits >= from) {
                let mut out = vec![0; samples.len() * kind.bytes];
                Writer::new(kind).write(&samples, &mut out);
                let more = kind.bits - from;
                let same: Vec<i32> = back(kind, &out).iter().map(|one| one >> more).collect();
                assert_eq!(same, numbers, "{from} bits as {kind:?}");
                assert!(
                    back(kind, &out)
                        .iter()
                        .all(|one| more == 0 || one % (1 << more) == 0)
                );
            }
        }
    }

    #[test]
    fn too_loud_is_only_as_loud_as_it_gets() {
        for kind in ALL {
            let mut out = vec![0; kind.bytes * 2];
            Writer::new(kind).write(&[1.5, -1.5], &mut out);
            let most = i32::MAX >> (32 - kind.bits);
            assert_eq!(back(kind, &out), [most, -most - 1], "{kind:?}");
        }
    }

    #[test]
    fn what_is_rounded_is_right_on_the_whole() {
        let kind = ALL[3];
        let mut out = vec![0; 40_000];
        Writer::new(kind).write(&[0.3 / 32_768.0; 20_000], &mut out);
        let mean = back(kind, &out).iter().sum::<i32>() as f32 / 20_000.0;
        assert!((mean - 0.3).abs() < 0.03, "{mean}");
    }
}

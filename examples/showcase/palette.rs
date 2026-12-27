//! One palette for the entire reel. A changing palette makes a still sky
//! shimmer and prevents lossless frame differencing in an indexed GIF.
use tiny_skia::Pixmap;

const SIZE: usize = 1 << 18;
fn key(c: &[u8; 4]) -> usize {
    (usize::from(c[0] >> 2) << 12) | (usize::from(c[1] >> 2) << 6) | usize::from(c[2] >> 2)
}

#[derive(Clone, Copy, Default)]
struct Bin {
    weight: f64,
    rgb: [f64; 3],
}
struct Section {
    bins: Vec<Bin>,
    center: [f64; 3],
    loss: f64,
    axis: usize,
}
impl Section {
    fn measure(bins: Vec<Bin>) -> Self {
        let mut center = [0.; 3];
        let mut variance = [0.; 3];
        let weight: f64 = bins.iter().map(|b| b.weight).sum();
        for b in &bins {
            for (m, v) in center.iter_mut().zip(b.rgb) {
                *m += b.weight * v / weight;
            }
        }
        for b in &bins {
            for d in 0..3 {
                variance[d] += b.weight * (b.rgb[d] - center[d]).powi(2);
            }
        }
        let axis = (0..3)
            .max_by(|&a, &b| variance[a].total_cmp(&variance[b]))
            .unwrap();
        Self {
            bins,
            center,
            loss: variance[axis],
            axis,
        }
    }
    fn divide(mut self) -> [Self; 2] {
        let a = self.axis;
        self.bins
            .sort_unstable_by(|x, y| x.rgb[a].total_cmp(&y.rgb[a]));
        let n = self
            .bins
            .partition_point(|b| b.rgb[a] < self.center[a])
            .clamp(1, self.bins.len() - 1);
        let second = self.bins.split_off(n);
        [Self::measure(self.bins), Self::measure(second)]
    }
}
pub struct Samples(Vec<Bin>);
impl Samples {
    pub fn new() -> Self {
        Self(vec![Bin::default(); SIZE])
    }
    pub fn learn(&mut self, frame: &Pixmap) {
        for c in frame.data().as_chunks::<4>().0 {
            let b = &mut self.0[key(c)];
            b.weight += 1.;
            for (sum, &v) in b.rgb.iter_mut().zip(c) {
                *sum += f64::from(v);
            }
        }
    }
    pub fn finish(self) -> Palette {
        let mut bins = Vec::new();
        for mut b in self.0.into_iter().filter(|b| b.weight > 0.) {
            for v in &mut b.rgb {
                *v /= b.weight;
            }
            // Rare eye and fur details still need space in the palette.
            b.weight = b.weight.powf(0.72);
            bins.push(b);
        }
        let mut cuts = vec![Section::measure(bins)];
        while cuts.len() < 255 {
            let Some(i) = (0..cuts.len())
                .filter(|&i| cuts[i].bins.len() > 1)
                .max_by(|&i, &j| cuts[i].loss.total_cmp(&cuts[j].loss))
            else {
                break;
            };
            let cut = cuts.swap_remove(i);
            cuts.extend(cut.divide());
        }
        let mut rgb = vec![0, 0, 0]; // index zero is reserved for unchanged pixels
        for c in cuts {
            rgb.extend(c.center.map(|v| v.round() as u8));
        }
        Palette {
            rgb,
            lut: vec![0; SIZE],
        }
    }
}
pub struct Palette {
    pub rgb: Vec<u8>,
    lut: Vec<u8>,
}
impl Palette {
    pub fn encode(&mut self, image: &Pixmap) -> Vec<u8> {
        image
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| {
                let slot = &mut self.lut[key(c)];
                if *slot == 0 {
                    let q = c.map(|v| i32::from(v & 252) + 2);
                    let colors = self.rgb.as_chunks::<3>().0;
                    *slot = (1..colors.len())
                        .min_by_key(|&i| {
                            let [r, g, b] = colors[i].map(i32::from);
                            3 * (q[0] - r).pow(2) + 4 * (q[1] - g).pow(2) + 2 * (q[2] - b).pow(2)
                        })
                        .unwrap() as u8;
                }
                *slot
            })
            .collect()
    }
}

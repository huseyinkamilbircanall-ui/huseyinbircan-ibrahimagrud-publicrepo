use crate::rig::*;
use macroquad::prelude::*;
#[derive(Default)]
pub struct Memory(pub Vec<(usize, Frame)>);
impl Memory {
    pub fn teach(&mut self, id: usize, f: Frame) {
        if self.0.len() == 256 {
            self.0.remove(0);
        }
        self.0.push((id, f));
    }
    pub fn predict(&self, f: &Frame) -> String {
        let mut best = (f32::INFINITY, 0);
        for (id, a) in &self.0 {
            if a.seen != f.seen {
                continue;
            }
            let mut sum = 0.;
            let mut n = 0;
            for i in 0..N {
                if f.seen[i] {
                    let diff = 2. * a.q[i].dot(f.q[i]).abs().min(1.).acos().to_degrees();
                    sum += diff * diff;
                    n += 1;
                }
            }
            if n > 0 {
                let rms = (sum / n as f32).sqrt();
                if rms < best.0 {
                    best = (rms, *id)
                }
            }
        }
        if self.0.is_empty() {
            "Teach pose   1 - 4".into()
        } else if best.0 > 12. {
            "Pose   unknown".into()
        } else {
            format!("Pose {}   {:.1} deg RMS", best.1, best.0)
        }
    }
}
#[test]
fn classification() {
    let mut m = Memory::default();
    let mut a = Frame {
        seen: [true; N],
        ..Default::default()
    };
    m.teach(2, a);
    a.q = [-Quat::IDENTITY; N];
    assert!(m.predict(&a).contains("Pose 2"));
    a.q = [Quat::from_rotation_x(1.); N];
    assert!(m.predict(&a).contains("unknown"));
}

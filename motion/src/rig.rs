use macroquad::prelude::*;
pub const N: usize = 45;
pub type Rot = [Quat; N];
pub const REST: Rot = [Quat::IDENTITY; N];
pub struct Joint {
    pub name: String,
    pub parent: usize,
    pub offset: Vec3,
    pub cap: f32,
}
pub fn rig() -> Vec<Joint> {
    let mut v = vec![];
    let mut add = |name: String, parent, offset, cap: f32| {
        v.push(Joint {
            name,
            parent,
            offset,
            cap: cap.to_radians(),
        })
    };
    add("pelvis".into(), 0, Vec3::ZERO, 180.);
    add("chest".into(), 0, Vec3::Y * 0.26, 45.);
    add("head".into(), 1, Vec3::Y * 0.32, 65.);
    for (k, side) in ["left", "right"].iter().enumerate() {
        let s = 1. - 2. * k as f32;
        let b = 3 + 21 * k;
        for (n, p, x, y, c) in [
            ("shoulder", 1, 0.22, 0.19, 115.),
            ("elbow", b, 0., -0.30, 110.),
            ("wrist", b + 1, 0., -0.26, 60.),
            ("hip", 0, 0.105, 0., 95.),
            ("knee", b + 3, 0., -0.43, 125.),
            ("ankle", b + 4, 0., -0.43, 45.),
        ] {
            add(format!("{side}_{n}"), p, vec3(x * s, y, 0.), c);
        }
        for (f, n) in ["thumb", "index", "middle", "ring", "little"]
            .iter()
            .enumerate()
        {
            for j in 0..3 {
                let p = if j == 0 { b + 2 } else { b + 5 + 3 * f + j };
                let o = if j == 0 {
                    vec3(
                        (f as f32 - 2.5) * 0.019 * s,
                        if f == 0 { -0.046 } else { -0.094 },
                        if f == 0 { 0.02 } else { 0. },
                    )
                } else {
                    -Vec3::Y * if j == 1 { 0.036 } else { 0.025 }
                };
                add(format!("{side}_{n}_{}", j + 1), p, o, 80.);
            }
        }
    }
    v
}
#[derive(Clone, Copy)]
pub struct Frame {
    pub ms: u64,
    pub root: Vec3,
    pub q: Rot,
    pub seen: [bool; N],
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            ms: 0,
            root: Vec3::ZERO,
            q: REST,
            seen: [false; N],
        }
    }
}
pub fn parse(line: &str, r: &[Joint]) -> Option<Frame> {
    let mut it = line.trim().split(',');
    let ms = it.next()?.parse().ok()?;
    let mut num = || it.next()?.parse::<f32>().ok().filter(|n| n.is_finite());
    let root = vec3(num()?, num()?, num()?);
    if root.length() > 100. {
        return None;
    }
    let mut f = Frame {
        ms,
        root,
        ..Default::default()
    };
    for token in it {
        let mut a = token.split(':');
        let name = a.next()?;
        let i = r.iter().position(|j| j.name == name)?;
        if f.seen[i] {
            return None;
        }
        let mut val = || a.next()?.parse::<f32>().ok();
        let q = Quat::from_xyzw(val()?, val()?, val()?, val()?);
        if a.next().is_some() || !(0.9..=1.1).contains(&q.length()) {
            return None;
        }
        f.q[i] = q.normalize();
        f.seen[i] = true;
    }
    f.seen.contains(&true).then_some(f)
}
pub fn encode(f: &Frame, r: &[Joint]) -> String {
    use std::fmt::Write;
    let mut s = format!("{},{},{},{}", f.ms, f.root.x, f.root.y, f.root.z);
    for (i, j) in r.iter().enumerate() {
        if f.seen[i] {
            let q = f.q[i];
            write!(s, ",{}:{}:{}:{}:{}", j.name, q.x, q.y, q.z, q.w).unwrap()
        }
    }
    s
}
pub fn local(f: &Frame, zero: &Rot, r: &[Joint]) -> Rot {
    let mut world = REST;
    let mut q = REST;
    for (i, j) in r.iter().enumerate() {
        let p = world[j.parent];
        world[i] = if f.seen[i] {
            (f.q[i] * zero[i].inverse()).normalize()
        } else {
            p
        };
        q[i] = (p.inverse() * world[i]).normalize();
    }
    q
}
pub fn fk(q: &Rot, root: Vec3, r: &[Joint], scale: f32) -> ([Vec3; N], Rot) {
    let mut p = [root; N];
    let mut w = REST;
    for (i, j) in r.iter().enumerate() {
        p[i] = p[j.parent] + w[j.parent] * (j.offset * scale);
        w[i] = (w[j.parent] * q[i]).normalize();
    }
    (p, w)
}
pub fn limit(mut q: Rot, r: &[Joint]) -> (Rot, usize) {
    let mut count = 0;
    for (a, j) in q.iter_mut().zip(r) {
        if a.w < 0. {
            *a = -*a
        }
        let (axis, angle) = a.to_axis_angle();
        if angle > j.cap {
            *a = Quat::from_axis_angle(axis, j.cap);
            count += 1
        }
    }
    (q, count)
}
pub fn demo(t: f32, r: &[Joint]) -> Frame {
    let x = Quat::from_rotation_x;
    let y = Quat::from_rotation_y;
    let z = Quat::from_rotation_z;
    let mut q = REST;
    let wave = (t * 2.2).sin();
    q[1] = y(0.23 * wave);
    q[2] = y(-0.3 * wave) * x(0.1 * (t * 3.).sin());
    for k in 0..2 {
        let b = 3 + k * 21;
        let s = 1. - 2. * k as f32;
        q[b] = z(s * (0.62 + 0.38 * s * wave)) * x(-0.34);
        q[b + 1] = z(s * (1.55 + 0.72 * s * wave)) * x(-0.6);
        q[b + 2] = y(s * 0.48 * (t * 3.).sin());
        let bend = 0.35 * (1. + (t * 1.6).sin());
        q[b + 3] = x(-bend);
        q[b + 4] = x(2. * bend);
        q[b + 5] = x(-bend);
        for j in 0..15 {
            let curl = 0.65 * (1. + (t * 3.4 - j as f32 * 0.23).sin());
            q[b + 6 + j] = x(-curl) * z(if j == 0 { -s * 0.68 } else { 0. });
        }
    }
    let root = vec3(0., 0.86 * ((0.35 * (1. + (t * 1.6).sin())).cos() - 1.), 0.);
    Frame {
        ms: (t * 1000.) as u64,
        root,
        q: fk(&q, root, r, 1.).1,
        seen: [true; N],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let r = rig();
        assert_eq!(r.len(), N);
        for tick in 0..600 {
            let f = demo(tick as f32 / 60., &r);
            let a = parse(&encode(&f, &r), &r).unwrap();
            let (_, w) = fk(&local(&a, &REST, &r), a.root, &r, 1.);
            for i in 0..N {
                assert!(w[i].dot(f.q[i]).abs() > 0.999999)
            }
        }
    }
    #[test]
    fn neutral() {
        let r = rig();
        let f = demo(2., &r);
        for a in local(&f, &f.q, &r) {
            assert!(a.w.abs() > 0.99999)
        }
    }
    #[test]
    fn invalid() {
        for t in [
            "0,0,0,0",
            "0,0,0,0,head:0:0:0:0",
            "1,NaN,0,0,head:0:0:0:1",
            "1,0,0,0,head:1:0:0:0,head:0:1:0:0",
        ] {
            assert!(parse(t, &rig()).is_none())
        }
    }
    #[test]
    fn missing() {
        let r = rig();
        let f = parse("1,0,0,0,chest:0:1:0:0", &r).unwrap();
        let a = local(&f, &REST, &r);
        assert_eq!(a[2], Quat::IDENTITY);
        assert_eq!(limit(a, &r).1, 1)
    }
}

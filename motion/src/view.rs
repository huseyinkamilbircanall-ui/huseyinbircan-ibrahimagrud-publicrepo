use crate::rig::*;
use macroquad::prelude::*;
use std::f32::consts::PI;
pub const MINT: Color = color_u8!(64, 230, 193, 255);
pub const BLUE: Color = color_u8!(104, 166, 255, 255);
pub const DIM: Color = color_u8!(155, 174, 197, 255);
pub const GOLD: Color = color_u8!(255, 174, 72, 255);
fn shell(pos: Vec3, q: Quat, size: Vec3, c: Color) {
    let mut m = Mesh {
        vertices: Vec::with_capacity(153),
        indices: Vec::with_capacity(768),
        texture: None,
    };
    for i in 0..=8 {
        let (a, b) = (PI * i as f32 / 8.).sin_cos();
        for j in 0..=16 {
            let (u, v) = (PI * j as f32 / 8.).sin_cos();
            let n = vec3(a * u, b, a * v);
            let norm = q * (n / size).normalize();
            let l = 0.46 + 0.54 * norm.dot(vec3(-0.45, 0.7, 0.55)).max(0.);
            let color = Color::new(c.r * l, c.g * l, c.b * l, 1.);
            m.vertices
                .push(Vertex::new2(pos + q * (n * size), Vec2::ZERO, color));
            if i < 8 && j < 16 {
                let k = i * 17 + j;
                m.indices.extend([k, k + 1, k + 17, k + 1, k + 18, k + 17])
            }
        }
    }
    draw_mesh(&m);
}
fn bone(a: Vec3, b: Vec3, r: f32, c: Color) {
    let d = b - a;
    shell(
        (a + b) * 0.5,
        Quat::from_rotation_arc(Vec3::Y, d.normalize()),
        vec3(r, d.length() * 0.57, r),
        c,
    )
}
pub fn body(
    r: &[Joint],
    q: &Rot,
    f: &Frame,
    robot: bool,
    angle: f32,
    zoom: f32,
    focus: usize,
    scale: f32,
) {
    let accent = if robot { BLUE } else { MINT };
    let skin = if robot {
        color_u8!(220, 234, 254, 255)
    } else {
        color_u8!(61, 197, 178, 255)
    };
    let dark = color_u8!(45, 65, 84, 255);
    let (p, w) = fk(q, f.root + vec3(0., 0.93 * scale, 0.), r, scale);
    let target = if focus == 0 {
        p[0] + Vec3::Y * 0.02
    } else {
        let i = if focus == 1 { 5 } else { 26 };
        p[i] - w[i] * Vec3::Y * 0.08
    };
    let span = if focus == 0 {
        2.55 * scale
    } else {
        0.48 * scale
    };
    let width = screen_width() as i32 / 2;
    let height = screen_height() as i32;
    let aspect = width as f32 / height as f32;
    set_camera(&Camera3D {
        position: target + vec3(angle.sin() * 4., 0.38, angle.cos() * 4.),
        target,
        up: Vec3::Y,
        projection: Projection::Orthographics,
        fovy: span * zoom * (0.78 / aspect).max(1.),
        aspect: Some(aspect),
        viewport: Some((if robot { width } else { 0 }, 0, width, height)),
        ..Default::default()
    });
    if focus == 0 {
        for j in -8..=8 {
            let a = j as f32 * 0.25;
            let c = color_u8!(34, 51, 70, 255);
            draw_line_3d(vec3(a, 0., -2.), vec3(a, 0., 2.), c);
            draw_line_3d(vec3(-2., 0., a), vec3(2., 0., a), c);
        }
        for i in 0..64 {
            let pt = |j: i32| {
                let a = PI * j as f32 / 32.;
                vec3(a.cos() * 0.55, 0.002, a.sin() * 0.55) + vec3(p[0].x, 0., p[0].z)
            };
            draw_line_3d(pt(i), pt(i + 1), accent)
        }
    }
    let part = |i: usize, o: Vec3, s: Vec3, c| shell(p[i] + w[i] * (o * scale), w[i], s * scale, c);
    part(0, Vec3::ZERO, vec3(0.165, 0.108, 0.105), skin);
    bone(p[0], p[1], 0.112 * scale, dark);
    part(1, vec3(0., 0.075, 0.), vec3(0.205, 0.218, 0.125), skin);
    part(1, vec3(0., 0.12, 0.121), vec3(0.065, 0.012, 0.008), dark);
    bone(
        p[1] + w[1] * Vec3::Y * 0.18 * scale,
        p[2],
        0.053 * scale,
        dark,
    );
    part(2, vec3(0., 0.079, 0.), vec3(0.098, 0.131, 0.104), skin);
    part(2, vec3(0., 0.085, 0.079), vec3(0.089, 0.045, 0.043), dark);
    part(2, vec3(0., 0.088, 0.12), vec3(0.055, 0.007, 0.006), accent);
    for b in [3, 24] {
        for (i, rad) in [(b, 0.061), (b + 1, 0.048), (b + 3, 0.084), (b + 4, 0.063)] {
            bone(p[i], p[i + 1], rad * scale, skin);
        }
        part(b + 2, vec3(0., -0.048, 0.), vec3(0.046, 0.061, 0.024), skin);
        part(
            b + 5,
            vec3(0., -0.03, 0.059),
            vec3(0.055, 0.04, 0.123),
            skin,
        );
        for j in b + 6..b + 21 {
            let end = if (j - b) % 3 == 2 {
                p[j] - w[j] * Vec3::Y * 0.021 * scale
            } else {
                p[j + 1]
            };
            bone(p[j], end, 0.008 * scale, skin);
        }
    }
    for i in 0..N {
        let finger = i >= 3 && (i - 3) % 21 >= 6;
        let size = if finger {
            0.008
        } else if i < 3 {
            0.032
        } else {
            [0.066, 0.047, 0.031, 0.06, 0.061, 0.04][(i - 3) % 21]
        };
        let c = if !f.seen[i] {
            DIM
        } else if robot && q[i].dot(f.q[i]).abs() < 0.99999 {
            GOLD
        } else if robot {
            dark
        } else {
            MINT
        };
        shell(p[i], w[i], Vec3::splat(size * scale), c);
    }
    set_default_camera();
}

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod memory;
mod rig;
mod view;
use macroquad::prelude::*;
use rig::*;
use std::{
    fs,
    io::Write,
    net::UdpSocket,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use view::{body, BLUE, DIM, GOLD, MINT};
fn conf() -> Conf {
    Conf {
        window_title: "Motion Lab   /   Kinematic studio".into(),
        window_width: 1280,
        window_height: 800,
        sample_count: 4,
        ..Default::default()
    }
}
fn label(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text(s, x, y, size, c);
}
fn button(s: &str, x: f32, y: f32, w: f32, on: bool) -> bool {
    let (mx, my) = mouse_position();
    let hover = Rect::new(x, y, w, 33.).contains(vec2(mx, my));
    draw_rectangle(
        x,
        y,
        w,
        33.,
        if on {
            MINT
        } else if hover {
            color_u8!(55, 80, 103, 255)
        } else {
            color_u8!(31, 47, 66, 255)
        },
    );
    label(
        s,
        x + (w - measure_text(s, None, 17, 1.).width) / 2.,
        y + 22.,
        17.,
        if on { BLACK } else { WHITE },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}
fn read_clip(r: &[Joint]) -> Result<Vec<Frame>, String> {
    let path = fs::read_dir(".")
        .map_err(|_| "Cannot read folder")?
        .flatten()
        .map(|x| x.path())
        .filter(|p| p.extension().is_some_and(|x| x == "motion"))
        .max_by_key(|p| p.metadata().and_then(|x| x.modified()).ok())
        .ok_or("No .motion recording found")?;
    let data = fs::read_to_string(path).map_err(|_| "Cannot read recording")?;
    let mut frames = Vec::new();
    for (i, s) in data.lines().enumerate() {
        let a = parse(s, r).ok_or_else(|| format!("Invalid frame {}", i + 1))?;
        if frames.last().is_some_and(|p: &Frame| p.ms >= a.ms) {
            return Err("Timestamps must increase".into());
        }
        frames.push(a)
    }
    if frames.is_empty() {
        return Err("Empty capture".into());
    }
    Ok(frames)
}
fn save(frames: &[Frame], r: &[Joint], limits: bool) -> std::io::Result<String> {
    let name = format!(
        "take-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    );
    let mut raw = fs::File::create_new(format!("{name}.motion"))?;
    let mut out = fs::File::create_new(format!("{name}.csv"))?;
    writeln!(
        out,
        "ms,joint,tracked,x_m,y_m,z_m,local_qx,local_qy,local_qz,local_qw"
    )?;
    for f in frames {
        writeln!(raw, "{}", encode(f, r))?;
        let mut q = local(f, &REST, r);
        if limits {
            q = limit(q, r).0
        }
        let (p, _) = fk(&q, f.root + Vec3::Y * 0.93, r, 1.);
        for i in 0..N {
            let a = q[i];
            let b = p[i];
            writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{}",
                f.ms, r[i].name, f.seen[i], b.x, b.y, b.z, a.x, a.y, a.z, a.w
            )?
        }
    }
    Ok(name)
}
#[macroquad::main(conf)]
async fn main() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::env::set_current_dir(exe.parent().unwrap());
    }
    let args: Vec<_> = std::env::args().collect();
    let preview = args.iter().any(|a| a == "--preview");
    let mut r = rig();
    let mut mem = memory::Memory::default();
    let mut profile = "Standard".to_string();
    if let Ok(txt) = fs::read_to_string("lengths.csv") {
        let mut custom = rig();
        let result = txt
            .lines()
            .filter(|x| !x.starts_with('#') && !x.is_empty())
            .try_for_each(|line| {
                let (name, value) = line.split_once(',')?;
                let j = custom
                    .iter_mut()
                    .find(|j| j.name == name && j.offset.length() > 0.)?;
                let len = value.parse::<f32>().ok()?;
                if !(0.01..=0.8).contains(&len) {
                    return None;
                }
                j.offset = j.offset.normalize() * len;
                Some(())
            });
        if result.is_some() {
            r = custom;
            profile = "Custom".into()
        } else {
            profile = "Invalid lengths".into()
        }
    }
    let check = args.iter().any(|a| a == "--check-live");
    let socket = UdpSocket::bind("127.0.0.1:49160")
        .and_then(|s| {
            s.set_nonblocking(true)?;
            Ok(s)
        })
        .ok();
    let mut buf = [0u8; 8192];
    let mut live = Frame::default();
    let mut last = None::<Instant>;
    let mut mode = if args.iter().any(|a| a == "--live") {
        1
    } else {
        0
    };
    let mut clip: Vec<Frame> = vec![];
    let mut recording = check;
    let mut take = Vec::<Frame>::new();
    let mut note = String::new();
    let mut zero = REST;
    let mut origin = Vec3::ZERO;
    let (mut t, mut angle, mut zoom, mut focus, mut limits, mut pause) =
        (0.4f32, 0.27f32, 1f32, 0usize, false, false);
    let mut frame = demo(t, &r);
    let mut ticks = 0;
    loop {
        let (w, h) = (screen_width(), screen_height());
        let mid = w / 2.;
        let bg = color_u8!(12, 21, 34, 255);
        clear_background(bg);
        if let Some(s) = &socket {
            for _ in 0..128 {
                let Ok((n, _)) = s.recv_from(&mut buf) else {
                    break;
                };
                if let Some(a) = std::str::from_utf8(&buf[..n])
                    .ok()
                    .and_then(|s| parse(s, &r))
                {
                    if a.ms > live.ms || last.is_none_or(|x| x.elapsed().as_millis() > 500) {
                        live = a;
                        last = Some(Instant::now())
                    }
                }
            }
        }
        let stale = last.is_none_or(|x| x.elapsed().as_millis() > 250);
        if is_mouse_button_down(MouseButton::Right) {
            angle += mouse_delta_position().x * 4.;
        }
        zoom = (zoom - mouse_wheel().1 * 0.06).clamp(0.45, 2.);
        if is_key_pressed(KeyCode::Home) {
            zoom = 1.;
            angle = 0.27;
            focus = 0
        }
        if is_key_pressed(KeyCode::Space) {
            pause = !pause
        }
        if !pause {
            t += get_frame_time();
            if mode == 0 {
                frame = demo(t, &r)
            } else if mode == 1 {
                frame = live
            } else if !clip.is_empty() {
                let start: u64 = clip[0].ms;
                let duration = clip.last().unwrap().ms - start;
                let at = start + ((t * 1000.) as u64 % duration.saturating_add(17));
                frame = clip[clip.partition_point(|a| a.ms <= at).saturating_sub(1)];
            }
        }
        if mode == 1 && !stale && !pause && is_key_pressed(KeyCode::C) {
            zero = frame.q;
            origin = frame.root;
            note = "Neutral pose saved".into()
        }
        if is_key_pressed(KeyCode::Backspace) {
            zero = REST;
            origin = Vec3::ZERO;
            note = "Calibration cleared".into()
        }
        let q = local(&frame, &zero, &r);
        let root = frame.root - origin;
        let mut display = Frame { q, root, ..frame };
        if mode == 1 && stale {
            display.seen = [false; N]
        }
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
            .into_iter()
            .enumerate()
        {
            if is_key_pressed(key) && display.seen.contains(&true) {
                mem.teach(i + 1, display)
            }
        }
        if is_key_pressed(KeyCode::Delete) {
            mem.0.clear()
        }
        let (target, count) = if limits { limit(q, &r) } else { (q, 0) };
        if recording
            && !pause
            && !(mode == 1 && stale)
            && take.last().is_none_or(|p| frame.ms > p.ms)
        {
            take.push(Frame {
                q: fk(&q, root, &r, 1.).1,
                ..display
            });
        }
        body(&r, &q, &display, false, angle, zoom, focus, 1.);
        body(&r, &target, &display, true, angle, zoom, focus, 1.);
        draw_rectangle(0., 0., w, 70., bg);
        draw_line(mid, 80., mid, h - 108., 1., color_u8!(45, 65, 84, 255));
        label(&mem.predict(&display), w - 320., 43., 17., MINT);
        label(&profile, 210., 43., 16., DIM);
        label("MOTION  /  LAB", 24., 43., 27., WHITE);
        for (i, s) in ["Demo", "Live UDP", "Replay"].iter().enumerate() {
            if button(s, mid - 145. + i as f32 * 99., 19., 92., mode == i) && !recording {
                let ok = if i == 2 {
                    match read_clip(&r) {
                        Ok(c) => {
                            clip = c;
                            true
                        }
                        Err(e) => {
                            note = e;
                            false
                        }
                    }
                } else {
                    true
                };
                if ok {
                    mode = i;
                    t = 0.;
                    pause = false;
                    zero = REST;
                    origin = Vec3::ZERO;
                    note.clear()
                }
            }
        }
        label(&format!("{} FPS", get_fps()), w - 103., 42., 19., DIM);
        draw_line(24., 69., w - 24., 69., 1., color_u8!(45, 65, 84, 255));
        label("01    PATCH INPUT", 25., 102., 20., MINT);
        label("02    HUMANOID", mid + 24., 102., 20., BLUE);
        let status = if mode == 1 && socket.is_none() {
            "Port unavailable".into()
        } else if mode == 1 && stale {
            "Waiting for data / pose held".into()
        } else {
            format!(
                "{} / 45 tracked   |   {} ms",
                display.seen.iter().filter(|x| **x).count(),
                frame.ms
            )
        };
        label(&status, 25., 128., 17., DIM);
        label(
            &if limits {
                format!("{} joints constrained", count)
            } else {
                "Direct rotation transfer".into()
            },
            mid + 24.,
            128.,
            17.,
            if count > 0 { GOLD } else { DIM },
        );
        draw_rectangle(0., h - 99., w, 99., bg);
        draw_line(
            24.,
            h - 99.,
            w - 24.,
            h - 99.,
            1.,
            color_u8!(45, 65, 84, 255),
        );
        let y = h - 84.;
        if button(if pause { "Play" } else { "Pause" }, 24., y, 83., false) {
            pause = !pause
        }
        if button(
            if limits { "Limits on" } else { "1:1 mode" },
            116.,
            y,
            110.,
            limits,
        ) && !recording
        {
            limits = !limits
        }
        if button(
            ["Full body", "Left hand", "Right hand"][focus],
            235.,
            y,
            115.,
            focus > 0,
        ) {
            focus = (focus + 1) % 3;
            zoom = 1.;
            angle = 0.27
        }
        if button(
            if recording { "Stop + save" } else { "Record" },
            359.,
            y,
            120.,
            recording,
        ) || is_key_pressed(KeyCode::R)
            || take.len() >= 18000
        {
            if recording {
                note = if take.is_empty() {
                    "No new frames".into()
                } else {
                    match save(&take, &r, limits) {
                        Ok(n) => format!("Saved {n}"),
                        Err(e) => e.to_string(),
                    }
                };
                take.clear();
                recording = false;
            } else if mode != 2 {
                recording = true;
                note.clear()
            } else {
                note = "Record Demo or Live input".into()
            }
        }
        label(
            &if recording {
                format!("REC   {} frames", take.len())
            } else {
                note.clone()
            },
            500.,
            y + 22.,
            17.,
            GOLD,
        );
        label("Right drag   Orbit       Wheel   Zoom       Home   Reset view       C   Neutral       Backspace   Clear       Space   Pause",25.,h-20.,16.,DIM);
        if check && (take.len() >= 30 || get_time() > 12.) {
            if take.len() >= 30 {
                let result = save(&take, &r, false).unwrap();
                let restored = read_clip(&r).unwrap();
                assert_eq!(restored.len(), take.len());
                fs::write("live-check.txt", format!("{} {}", result, restored.len())).unwrap();
            }
            break;
        }
        if preview && ticks == 8 {
            get_screen_data().export_png("preview.png");
            break;
        }
        ticks += 1;
        next_frame().await
    }
}

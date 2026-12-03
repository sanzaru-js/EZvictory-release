//! Noclip (the overlay's Cheats tab, F5): the player flies through walls.
//!
//! The ped's position cannot be written: its matrix (ped +0x40 right, +0x50
//! forward, +0x60 up, +0x70 position) and the copies near it (`[+0x28]`
//! +0x190 / +0x210, `[+0x38]` +0x80) are rewritten from the physics before
//! the next update (measured 2026-12-03). The game's own set position is
//! called instead: the ped's vtable entry 47 (`+0x52ae150` for the player),
//! `(entity, &world position, update world, update physics, warp)`. It takes
//! a world position and keeps it as a 32 m sector and the place in it: the
//! sector's x and y as two i16 in the position's fourth float, x and y less
//! 32 m times them in the first two (z as it is).
//!
//! Each tick (handed to the game's task queue 4, on its update, at most
//! every 10 ms) moves our own position by the input over the time since the
//! last tick and sets it, so gravity never builds up. Input: the stand-in
//! pad's left stick (W/A/S/D) along the camera (the view constants the
//! indirect-light stand-in reads, `feed::camera_dirs`; the ped's own axes
//! when there are none), RT/LT (C/Z, Space) up and down, A (Enter,
//! Shift) faster; while on, the title sees none of these.
//!
//! `VICTORY_EZ_NOCLIP_ROUTE=x,y,z/x,y,z/...` (benches; `/` as the overrides
//! field cuts at `;`): once on, the player
//! flies to each world point in turn at the fast speed, whatever the input,
//! then stays at the last; each point reached is logged.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::Instant;

use victory_gpu::overlay::feed;

use crate::title_settings::peek;

/// The ped's set position in its vtable, and where the player's is.
const SET_POSITION_SLOT: usize = 47;
const SET_POSITION: usize = 0x52a_e150;
/// The ped's matrix: right, forward, position (16 bytes each).
const RIGHT: usize = 0x40;
const FORWARD: usize = 0x50;
const POSITION: usize = 0x70;
/// A position sector's size.
const SECTOR: f32 = 32.0;
/// Speed, m/s, and with A held.
const SPEED: f32 = 10.0;
const FAST: f32 = 45.0;

static F5_DOWN: AtomicBool = AtomicBool::new(false);
/// The input while on: stick x, y, up (-1..1), fast (0/1), as f32 bits.
static INPUT: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];

/// The stand-in pad's state as the poll made it (`modules::gameinput`):
/// F5 toggles noclip; while on, the input is kept for [`tick`] and `true`
/// says the title is not to see it.
pub(crate) fn input(f5: bool, x: f32, y: f32, up: f32, fast: bool) -> bool {
    if f5 && !F5_DOWN.swap(true, Relaxed) {
        if feed::cheats_enabled() {
            feed::set_noclip(!feed::noclip());
        } else {
            tracing::info!("noclip: F5 does nothing while the Cheats tab is off (VICTORY_CHEATS)");
        }
    } else if !f5 {
        F5_DOWN.store(false, Relaxed);
    }
    let on = feed::noclip();
    let values = if on { [x, y, up.clamp(-1.0, 1.0), if fast { 1.0 } else { 0.0 }] } else { [0.0; 4] };
    for (slot, v) in INPUT.iter().zip(values) {
        slot.store(v.to_bits(), Relaxed);
    }
    on
}

struct Fly {
    ped: usize,
    /// World position.
    at: [f32; 3],
    last: Instant,
    /// When it last said where it is (the log, the menu).
    said: Instant,
    /// The next point of [`route`].
    leg: usize,
    /// When the route began.
    began: Instant,
}

/// `VICTORY_EZ_NOCLIP_ROUTE`, world points (empty: none).
fn route() -> &'static [[f32; 3]] {
    static ROUTE: std::sync::OnceLock<Vec<[f32; 3]>> = std::sync::OnceLock::new();
    ROUTE.get_or_init(|| {
        let Ok(spec) = std::env::var("VICTORY_EZ_NOCLIP_ROUTE") else { return Vec::new() };
        let points: Vec<[f32; 3]> = spec
            .split([';', '/'])
            .filter_map(|p| {
                let v: Vec<f32> = p.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                (v.len() == 3).then(|| [v[0], v[1], v[2]])
            })
            .collect();
        tracing::info!(points = points.len(), "noclip: route asked for (VICTORY_EZ_NOCLIP_ROUTE)");
        points
    })
}

static FLY: Mutex<Option<Fly>> = Mutex::new(None);

fn float(at: usize) -> Option<f32> {
    peek(at, 4).map(|v| f32::from_bits(v as u32))
}

fn vec3(at: usize) -> Option<[f32; 3]> {
    Some([float(at)?, float(at + 4)?, float(at + 8)?])
}

/// The ped's world position: its place in the sector plus the sector.
fn world(ped: usize) -> Option<[f32; 3]> {
    let [x, y, z] = vec3(ped + POSITION)?;
    let sector = peek(ped + POSITION + 12, 4)? as u32;
    let (sx, sy) = (sector as u16 as i16, (sector >> 16) as u16 as i16);
    Some([x + SECTOR * f32::from(sx), y + SECTOR * f32::from(sy), z])
}

fn off(why: &str) {
    feed::set_noclip(false);
    feed::set_noclip_status(why.to_owned());
    tracing::info!(why, "noclip: turned off");
}

/// One noclip step on the game's update (`title_cheats::run`): `ped` is the
/// player's, `vehicle` the player's vehicle (`[+0xab760c8]`, 0: none).
pub(crate) fn tick(base: usize, ped: usize, vehicle: usize) {
    let mut fly = FLY.lock().unwrap_or_else(|e| e.into_inner());
    if !feed::noclip() {
        *fly = None;
        return;
    }
    if ped == 0 {
        return;
    }
    let set = peek(ped, 8).and_then(|vt| peek(vt as usize + SET_POSITION_SLOT * 8, 8)).unwrap_or(0) as usize;
    if set.wrapping_sub(base) != SET_POSITION {
        *fly = None;
        return off(&format!("not the expected set position ({:#x}): another build, or not on foot", set.wrapping_sub(base)));
    }
    let Some(now_at) = world(ped) else { return };
    // In a vehicle the ped sits where the vehicle is: setting the ped there
    // is not tried (no flag for "in a vehicle" is known; within 3 m of the
    // player's vehicle counts).
    if fly.is_none()
        && vehicle != 0
        && let Some(car) = world(vehicle)
        && (0..3).map(|k| (car[k] - now_at[k]).powi(2)).sum::<f32>() < 9.0
    {
        return off("in or next to a vehicle: noclip moves the player on foot only");
    }
    let now = Instant::now();
    let f = fly.get_or_insert_with(|| {
        tracing::info!(x = now_at[0], y = now_at[1], z = now_at[2], "noclip: flying from here");
        Fly { ped, at: now_at, last: now, said: now, leg: 0, began: now }
    });
    if f.ped != ped {
        *f = Fly { ped, at: now_at, last: now, said: now, leg: 0, began: now };
    }
    let dt = now.duration_since(f.last).as_secs_f32().min(0.1);
    f.last = now;
    let input: [f32; 4] = std::array::from_fn(|i| f32::from_bits(INPUT[i].load(Relaxed)));
    let (right, forward) = feed::camera_dirs()
        .or_else(|| Some((vec3(ped + RIGHT)?, vec3(ped + FORWARD)?)))
        .unwrap_or(([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    let route = route();
    if route.is_empty() {
        let speed = if input[3] > 0.5 { FAST } else { SPEED } * dt;
        for k in 0..3 {
            f.at[k] += (forward[k] * input[1] + right[k] * input[0]) * speed;
        }
        f.at[2] += input[2] * speed;
    } else if let Some(to) = route.get(f.leg) {
        let d: [f32; 3] = std::array::from_fn(|k| to[k] - f.at[k]);
        let dist = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        let step = FAST * dt;
        if dist <= step {
            f.at = *to;
            f.leg += 1;
            tracing::info!(
                point = f.leg, of = route.len(), seconds = now.duration_since(f.began).as_secs_f32(),
                "noclip: route point reached"
            );
        } else {
            for k in 0..3 {
                f.at[k] += d[k] / dist * step;
            }
        }
    }
    #[repr(C, align(16))]
    struct Position([f32; 4]);
    let to = Position([f.at[0], f.at[1], f.at[2], 0.0]);
    type SetPosition = unsafe extern "system" fn(usize, *const Position, u8, u8, u8);
    let warp = u8::from(std::env::var_os("VICTORY_EZ_NOCLIP_WARP").is_none_or(|v| v != "0"));
    // SAFETY: the game's set position (the ped's own vtable entry, at the
    // offset expected), on its update thread, with a 16-byte aligned world
    // position, as its own callers.
    unsafe { std::mem::transmute::<usize, SetPosition>(set)(ped, &to, 1, 1, warp) };
    if now.duration_since(f.said).as_secs_f32() >= 1.0 {
        f.said = now;
        let back = world(ped).unwrap_or_default();
        let text = format!("at {:.1}, {:.1}, {:.1}", f.at[0], f.at[1], f.at[2]);
        tracing::info!(
            x = f.at[0], y = f.at[1], z = f.at[2], read_back = ?back, camera = ?feed::camera_dirs(), input = ?input,
            "noclip: where the player is (each second while on)"
        );
        feed::set_noclip_status(text);
    }
}

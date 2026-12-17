//! The cat's state machine — pure, with no platform dependencies.
//!
//! Rules kept on purpose:
//!  * the cat chases the last known mouse position, moving at most
//!    `speed` pixels per tick (10 px every 100 ms);
//!  * it stops at `IDLE_STOP_DISTANCE` (48 px) from the cursor and enters `idle()`;
//!  * `idle_time` is never reset to zero, only decremented — that is what
//!    produces the "alert" (startled pose) before it runs again;
//!  * once stopped, there is a random chance (~1/200 per tick) of
//!    dozing off or scratching itself.

use crate::sprites::{Anim, Cell};

/// Distance (px) at which the cat considers it has "arrived" at the cursor.
pub const IDLE_STOP_DISTANCE: f64 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// Usable area (Windows virtual screen, already inset by the sprite radius).
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// xorshift64* — enough randomness for "occasionally nap",
/// without pulling in the `rand` crate.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

pub struct Cat {
    /// Cat center, in physical pixels.
    pub pos: Point,
    /// Last known cursor position.
    pub mouse: Point,
    pub speed: f64,
    pub frame_count: u32,
    pub idle_time: u32,
    pub idle_anim: Option<Anim>,
    pub idle_anim_frame: u32,
    pub force_sleep: bool,
    pub nudge: bool,
    pub grabbing: bool,
    pub grab_stop: bool,
    /// Spritesheet cell to draw right now.
    pub cell: Cell,
    rng: Rng,
}

impl Cat {
    pub fn new(pos: Point, mouse: Point, speed: f64, seed: u64) -> Self {
        Self {
            pos,
            mouse,
            speed,
            frame_count: 0,
            idle_time: 0,
            idle_anim: None,
            idle_anim_frame: 0,
            force_sleep: false,
            nudge: false,
            grabbing: false,
            grab_stop: true,
            cell: Anim::Idle.cells()[0],
            rng: Rng::new(seed),
        }
    }

    fn reset_idle_animation(&mut self) {
        self.idle_anim = None;
        self.idle_anim_frame = 0;
    }

    /// One loop tick (~100 ms). Updates `cell` and `pos`.
    pub fn tick(&mut self, bounds: Bounds) {
        self.frame_count = self.frame_count.wrapping_add(1);

        if self.grabbing {
            // While the user drags, the cat chases nothing.
            if self.grab_stop {
                self.cell = Anim::Alert.cells()[0];
            }
            return;
        }

        let dx = self.pos.x - self.mouse.x;
        let dy = self.pos.y - self.mouse.y;
        let dist = (dx * dx + dy * dy).sqrt();

        // Already asleep and the cursor is still "on" the cat: it stops moving.
        if self.force_sleep && dx.abs() < self.speed && dy.abs() < self.speed {
            self.pos = self.mouse;
            self.idle(bounds);
            return;
        }

        if (dist < self.speed || dist < IDLE_STOP_DISTANCE) && !self.force_sleep {
            self.idle(bounds);
            return;
        }

        self.reset_idle_animation();

        if self.idle_time > 1 {
            // Alert pose before dashing off.
            self.cell = Anim::Alert.cells()[0];
            self.idle_time = self.idle_time.min(7) - 1;
            return;
        }

        // `dist` is always >= speed here, so normalization is safe.
        let (nx, ny) = (dx / dist, dy / dist);
        self.cell = direction(nx, ny).cell(self.frame_count);

        self.pos.x -= nx * self.speed;
        self.pos.y -= ny * self.speed;
        self.pos.x = self.pos.x.clamp(bounds.min_x, bounds.max_x);
        self.pos.y = self.pos.y.clamp(bounds.min_y, bounds.max_y);
    }

    fn idle(&mut self, bounds: Bounds) {
        self.idle_time += 1;

        if self.idle_time > 10 && self.idle_anim.is_none() && self.rng.next().is_multiple_of(200) {
            let mut options = vec![Anim::Sleeping, Anim::ScratchSelf];
            if self.pos.x < bounds.min_x + 32.0 {
                options.push(Anim::ScratchWallW);
            }
            if self.pos.y < bounds.min_y + 32.0 {
                options.push(Anim::ScratchWallN);
            }
            if self.pos.x > bounds.max_x - 32.0 {
                options.push(Anim::ScratchWallE);
            }
            if self.pos.y > bounds.max_y - 32.0 {
                options.push(Anim::ScratchWallS);
            }
            let pick = (self.rng.next() as usize) % options.len();
            self.idle_anim = Some(options[pick]);
        }

        if self.force_sleep {
            self.idle_anim = Some(Anim::Sleeping);
        }

        match self.idle_anim {
            Some(Anim::Sleeping) => {
                if self.nudge {
                    self.nudge = false;
                    self.reset_idle_animation();
                }
                if self.idle_anim_frame < 8 {
                    self.cell = Anim::Tired.cells()[0];
                } else {
                    self.cell = Anim::Sleeping.cell(self.idle_anim_frame / 4);
                }
                if self.idle_anim_frame > 192 && !self.force_sleep {
                    self.reset_idle_animation();
                }
            }
            Some(
                anim @ (Anim::ScratchWallN
                | Anim::ScratchWallS
                | Anim::ScratchWallE
                | Anim::ScratchWallW
                | Anim::ScratchSelf),
            ) => {
                self.cell = anim.cell(self.idle_anim_frame);
                if self.idle_anim_frame > 9 {
                    self.reset_idle_animation();
                }
            }
            _ => {
                self.cell = Anim::Idle.cells()[0];
                return;
            }
        }

        self.idle_anim_frame += 1;
    }

    /// Double-click / hotkey: sleeps where it is (or wakes up).
    pub fn toggle_sleep(&mut self) {
        self.nudge = false;
        self.reset_idle_animation();
        self.force_sleep = !self.force_sleep;
        if self.force_sleep {
            // Sleeps exactly where it is: the target becomes the cat itself.
            self.mouse = self.pos;
        }
    }

    pub fn begin_grab(&mut self) {
        self.grabbing = true;
        self.grab_stop = true;
    }

    pub fn end_grab(&mut self) {
        self.grabbing = false;
        self.grab_stop = true;
        self.nudge = true;
        self.reset_idle_animation();
        if self.force_sleep {
            // A sleeping cat stays asleep where it was dropped, instead of
            // running back to the spot where sleep was toggled on.
            self.mouse = self.pos;
        }
    }

    /// Sprite while dragging: scratches the wall opposite to the movement direction.
    pub fn grab_sprite(&mut self, dx: f64, dy: f64) {
        let (adx, ady) = (dx.abs(), dy.abs());
        if adx > ady && adx > 10.0 {
            self.grab_stop = false;
            self.cell = (if dx > 0.0 {
                Anim::ScratchWallW
            } else {
                Anim::ScratchWallE
            })
            .cells()[0];
        } else if ady > adx && ady > 10.0 {
            self.grab_stop = false;
            self.cell = (if dy > 0.0 {
                Anim::ScratchWallN
            } else {
                Anim::ScratchWallS
            })
            .cells()[0];
        }
    }
}

/// Maps the normalized cat->cursor vector to a direction animation.
/// Same +-0.5 thresholds as the original: `ny > 0.5` = north, etc.
pub fn direction(nx: f64, ny: f64) -> Anim {
    // -1 = north/west, 1 = south/east (y grows downward on screen)
    let v = if ny > 0.5 {
        -1
    } else if ny < -0.5 {
        1
    } else {
        0
    };
    let h = if nx > 0.5 {
        -1
    } else if nx < -0.5 {
        1
    } else {
        0
    };

    match (v, h) {
        (-1, -1) => Anim::NW,
        (-1, 0) => Anim::N,
        (-1, 1) => Anim::NE,
        (0, -1) => Anim::W,
        (0, 1) => Anim::E,
        (1, -1) => Anim::SW,
        (1, 0) => Anim::S,
        (1, 1) => Anim::SE,
        // Unreachable for a unit vector (at least one axis exceeds 0.5),
        // but a fallback is kept so an invalid cell is never drawn.
        _ => Anim::E,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::SQRT_2;

    fn bounds() -> Bounds {
        Bounds {
            min_x: 16.0,
            min_y: 16.0,
            max_x: 1900.0,
            max_y: 1000.0,
        }
    }

    #[test]
    fn directions_follow_the_original_thresholds() {
        assert_eq!(direction(-1.0, 0.0), Anim::E);
        assert_eq!(direction(1.0, 0.0), Anim::W);
        assert_eq!(direction(0.0, 1.0), Anim::N);
        assert_eq!(direction(0.0, -1.0), Anim::S);
        assert_eq!(direction(-SQRT_2 / 2.0, SQRT_2 / 2.0), Anim::NE);
        assert_eq!(direction(SQRT_2 / 2.0, -SQRT_2 / 2.0), Anim::SW);
    }

    #[test]
    fn direction_is_always_defined_for_a_unit_vector() {
        for i in 0..360 {
            let a = (i as f64).to_radians();
            let (nx, ny) = (a.cos(), a.sin());
            assert!((nx * nx + ny * ny - 1.0).abs() < 1e-9);
            // Only needs to return one of the 8 directions (never panic).
            let _ = direction(nx, ny);
        }
    }

    #[test]
    fn moves_at_most_ten_pixels_per_tick() {
        let mut neko = Cat::new(Point::new(500.0, 500.0), Point::new(0.0, 0.0), 10.0, 7);
        let before = neko.pos;
        neko.tick(bounds());
        let moved = ((neko.pos.x - before.x).powi(2) + (neko.pos.y - before.y).powi(2)).sqrt();
        assert!((moved - 10.0).abs() < 1e-6, "moved {moved}");
    }

    #[test]
    fn distance_to_cursor_shrinks_every_tick() {
        let mut neko = Cat::new(Point::new(500.0, 500.0), Point::new(0.0, 500.0), 10.0, 7);
        let mut last = 500.0;
        for _ in 0..10 {
            neko.tick(bounds());
            let d = (neko.pos.x - neko.mouse.x).abs();
            assert!(d <= last, "distance increased");
            last = d;
        }
        assert!(
            (last - 400.0).abs() < 1e-6,
            "10 ticks * 10px = 100px, {last} left"
        );
    }

    #[test]
    fn stops_at_the_stop_distance() {
        let mut neko = Cat::new(Point::new(48.0, 500.0), Point::new(11.0, 500.0), 10.0, 7);
        for _ in 0..50 {
            neko.tick(bounds());
        }
        let d = (neko.pos.x - neko.mouse.x).abs();
        assert!(d <= IDLE_STOP_DISTANCE, "did not stop, distance {d}");
        assert_eq!(neko.cell, Anim::Idle.cells()[0]);
    }

    #[test]
    fn never_leaves_the_usable_area() {
        let mut neko = Cat::new(
            Point::new(100.0, 100.0),
            Point::new(-5000.0, -5000.0),
            10.0,
            7,
        );
        for _ in 0..500 {
            neko.tick(bounds());
            assert!(neko.pos.x >= bounds().min_x - 1e-9 && neko.pos.y >= bounds().min_y - 1e-9);
        }
        assert_eq!(neko.pos.x, bounds().min_x);
        assert_eq!(neko.pos.y, bounds().min_y);
    }

    #[test]
    fn sleeping_freezes_the_target_on_the_cat_itself() {
        let mut neko = Cat::new(Point::new(500.0, 500.0), Point::new(0.0, 0.0), 10.0, 7);
        neko.toggle_sleep();
        assert!(neko.force_sleep);
        assert_eq!(neko.mouse, neko.pos);

        // First tick: "tired" pose.
        neko.tick(bounds());
        assert_eq!(neko.cell, Anim::Tired.cells()[0]);

        // After ~8 ticks it actually lies down.
        for _ in 0..10 {
            neko.tick(bounds());
        }
        assert_eq!(neko.pos, Point::new(500.0, 500.0));
        assert!(Anim::Sleeping.cells().contains(&neko.cell));
    }

    #[test]
    fn sleeping_cat_stays_asleep_where_it_is_dropped() {
        let mut neko = Cat::new(Point::new(500.0, 500.0), Point::new(0.0, 0.0), 10.0, 7);
        neko.toggle_sleep();
        for _ in 0..20 {
            neko.tick(bounds());
        }
        assert!(Anim::Sleeping.cells().contains(&neko.cell));

        neko.begin_grab();
        neko.pos = Point::new(800.0, 400.0);
        neko.tick(bounds());
        neko.end_grab();

        for _ in 0..20 {
            neko.tick(bounds());
            assert_eq!(neko.pos, Point::new(800.0, 400.0), "ran back to old spot");
        }
        assert!(Anim::Sleeping.cells().contains(&neko.cell));
    }

    #[test]
    fn dragging_turns_off_the_chase() {
        let mut neko = Cat::new(Point::new(500.0, 500.0), Point::new(0.0, 0.0), 10.0, 7);
        neko.begin_grab();
        neko.tick(bounds());
        assert_eq!(neko.pos, Point::new(500.0, 500.0));
        assert_eq!(neko.cell, Anim::Alert.cells()[0]);
    }
}

//! Cat behaviour: what it does when you type, point or stay away.

use std::time::Duration;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Hand {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Button {
    Left,
    Right,
}

/// A small displacement in art units, for the cat's mouse and its eyes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Offset {
    pub x: i8,
    pub y: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Reaction {
    WakeUp,
    Tap(Hand),
    MouseMoved(Offset),
    Looked(Offset),
    Click(Button),
    FallAsleep,
    Petted,
}

const LEFT_HAND_KEYS: &[&str] = &[
    "Escape",
    "BackQuote",
    "Num1",
    "Num2",
    "Num3",
    "Num4",
    "Num5",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "Tab",
    "KeyQ",
    "KeyW",
    "KeyE",
    "KeyR",
    "KeyT",
    "CapsLock",
    "KeyA",
    "KeyS",
    "KeyD",
    "KeyF",
    "KeyG",
    "ShiftLeft",
    "IntlBackslash",
    "KeyZ",
    "KeyX",
    "KeyC",
    "KeyV",
    "KeyB",
    "ControlLeft",
    "MetaLeft",
    "Alt",
];

/// Screen pixels needed to move the cat's mouse by one art unit.
const PIXELS_PER_UNIT: f64 = 8.0;
const PAD_HALF_WIDTH: f64 = 10.0;
const PAD_HALF_HEIGHT: f64 = 6.0;
/// Pointer distance that turns the eyes by one art unit.
const GAZE_PIXELS_PER_UNIT: f64 = 80.0;
const GAZE_REACH: (f64, f64) = (3.0, 2.0);

/// Returns `next` only when the drawing has to change.
fn changed(shown: &mut Offset, next: Offset) -> Option<Offset> {
    (std::mem::replace(shown, next) != next).then_some(next)
}

#[derive(Default)]
struct Eyes {
    centre: Option<(f64, f64)>,
    shown: Offset,
}

impl Eyes {
    /// Returns the new gaze only when the drawing has to change.
    fn follow(&mut self, pointer: (f64, f64)) -> Option<Offset> {
        let centre = self.centre?;
        let turn = |delta: f64, reach: f64| {
            (delta / GAZE_PIXELS_PER_UNIT).clamp(-reach, reach).round() as i8
        };
        let gaze = Offset {
            x: turn(pointer.0 - centre.0, GAZE_REACH.0),
            y: turn(pointer.1 - centre.1, GAZE_REACH.1),
        };
        changed(&mut self.shown, gaze)
    }
}

/// The cat's own mouse: it follows the movement of the real one, inside its pad.
#[derive(Default)]
struct CatMouse {
    pointer: Option<(f64, f64)>,
    place: (f64, f64),
    shown: Offset,
}

impl CatMouse {
    /// Returns the new offset only when the drawing has to change.
    fn follow(&mut self, pointer: (f64, f64)) -> Option<Offset> {
        let (previous_x, previous_y) = self.pointer.replace(pointer)?;
        let slide = |place: f64, delta: f64, limit: f64| {
            (place + delta / PIXELS_PER_UNIT).clamp(-limit, limit)
        };
        self.place = (
            slide(self.place.0, pointer.0 - previous_x, PAD_HALF_WIDTH),
            slide(self.place.1, pointer.1 - previous_y, PAD_HALF_HEIGHT),
        );
        let offset = Offset {
            x: self.place.0.round() as i8,
            y: self.place.1.round() as i8,
        };
        changed(&mut self.shown, offset)
    }
}

pub struct Cat {
    mouse: CatMouse,
    eyes: Eyes,
    sleep_after: Duration,
    last_activity: Duration,
    sleeping: bool,
    space_hand: Hand,
}

impl Cat {
    pub fn new(sleep_after: Duration) -> Self {
        Cat {
            sleep_after,
            last_activity: Duration::ZERO,
            sleeping: false,
            space_hand: Hand::Left,
            mouse: CatMouse::default(),
            eyes: Eyes::default(),
        }
    }

    /// `key` is the physical key name, such as `KeyA` or `ShiftLeft`.
    pub fn key_pressed(&mut self, key: &str, now: Duration) -> Vec<Reaction> {
        let wake = self.activity(now);
        let tap = Reaction::Tap(self.hand_for(key));
        wake.into_iter().chain([tap]).collect()
    }

    /// Any sign that the person is there, such as a mouse move.
    pub fn activity(&mut self, now: Duration) -> Option<Reaction> {
        self.last_activity = now;
        std::mem::take(&mut self.sleeping).then_some(Reaction::WakeUp)
    }

    /// A caress. A sleeping cat does not notice it.
    pub fn pet(&mut self, now: Duration) -> Option<Reaction> {
        if self.sleeping {
            return None;
        }
        self.last_activity = now;
        Some(Reaction::Petted)
    }

    /// Sends the cat to sleep before its time.
    pub fn nap(&mut self) -> Option<Reaction> {
        if self.sleeping {
            return None;
        }
        self.sleeping = true;
        Some(Reaction::FallAsleep)
    }

    /// `centre` is where the cat's face is on the screen.
    pub fn placed_at(&mut self, centre: (f64, f64)) {
        self.eyes.centre = Some(centre);
    }

    /// `position` is the pointer on the screen. Only its movement matters.
    pub fn pointer_moved(&mut self, position: (f64, f64), now: Duration) -> Vec<Reaction> {
        let wake = self.activity(now);
        let moved = self.mouse.follow(position).map(Reaction::MouseMoved);
        let looked = self.eyes.follow(position).map(Reaction::Looked);
        wake.into_iter().chain(moved).chain(looked).collect()
    }

    pub fn clicked(&mut self, button: Button, now: Duration) -> Vec<Reaction> {
        let wake = self.activity(now);
        wake.into_iter().chain([Reaction::Click(button)]).collect()
    }

    pub fn tick(&mut self, now: Duration) -> Option<Reaction> {
        let idle = now.saturating_sub(self.last_activity);
        if idle < self.sleep_after {
            return None;
        }
        self.nap()
    }

    fn hand_for(&mut self, key: &str) -> Hand {
        if key == "Space" {
            let hand = self.space_hand;
            self.space_hand = hand.other();
            return hand;
        }
        if LEFT_HAND_KEYS.contains(&key) {
            return Hand::Left;
        }
        Hand::Right
    }
}

impl Hand {
    fn other(self) -> Self {
        match self {
            Hand::Left => Hand::Right,
            Hand::Right => Hand::Left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLEEP_AFTER: Duration = Duration::from_secs(30);

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn cat() -> Cat {
        Cat::new(SLEEP_AFTER)
    }

    #[test]
    fn taps_the_hand_on_the_same_side_as_the_key() {
        let cases = [
            ("KeyA", Hand::Left),
            ("KeyT", Hand::Left),
            ("Num5", Hand::Left),
            ("ShiftLeft", Hand::Left),
            ("KeyY", Hand::Right),
            ("KeyP", Hand::Right),
            ("Num6", Hand::Right),
            ("Return", Hand::Right),
        ];
        for (key, hand) in cases {
            assert_eq!(
                cat().key_pressed(key, at(0)),
                vec![Reaction::Tap(hand)],
                "{key}"
            );
        }
    }

    #[test]
    fn alternates_hands_on_the_space_bar() {
        let mut cat = cat();
        let first = cat.key_pressed("Space", at(0));
        let second = cat.key_pressed("Space", at(1));
        assert_ne!(first, second);
    }

    #[test]
    fn unknown_key_still_taps() {
        assert_eq!(cat().key_pressed("Unknown(999)", at(0)).len(), 1);
    }

    #[test]
    fn falls_asleep_once_after_the_idle_time() {
        let mut cat = cat();
        assert_eq!(cat.tick(at(29)), None);
        assert_eq!(cat.tick(at(30)), Some(Reaction::FallAsleep));
        assert_eq!(cat.tick(at(31)), None);
    }

    #[test]
    fn activity_delays_sleep() {
        let mut cat = cat();
        cat.activity(at(20));
        assert_eq!(cat.tick(at(30)), None);
        assert_eq!(cat.tick(at(50)), Some(Reaction::FallAsleep));
    }

    #[test]
    fn a_key_wakes_the_cat_before_the_tap() {
        let mut cat = cat();
        cat.tick(at(30));
        assert_eq!(
            cat.key_pressed("KeyA", at(40)),
            vec![Reaction::WakeUp, Reaction::Tap(Hand::Left)]
        );
    }

    #[test]
    fn mouse_activity_wakes_the_cat_once() {
        let mut cat = cat();
        cat.tick(at(30));
        assert_eq!(cat.activity(at(40)), Some(Reaction::WakeUp));
        assert_eq!(cat.activity(at(41)), None);
    }

    #[test]
    fn tolerates_a_tick_older_than_the_last_activity() {
        let mut cat = cat();
        cat.activity(at(10));
        assert_eq!(cat.tick(at(5)), None);
    }

    fn offset(x: i8, y: i8) -> Reaction {
        Reaction::MouseMoved(Offset { x, y })
    }

    #[test]
    fn the_first_pointer_position_is_only_a_reference() {
        assert_eq!(cat().pointer_moved((500.0, 500.0), at(0)), vec![]);
    }

    #[test]
    fn the_cat_mouse_follows_the_pointer_direction() {
        let mut cat = cat();
        cat.pointer_moved((500.0, 500.0), at(0));
        assert_eq!(
            cat.pointer_moved((540.0, 484.0), at(0)),
            vec![offset(5, -2)]
        );
    }

    #[test]
    fn the_cat_mouse_stays_on_its_pad() {
        let mut cat = cat();
        cat.pointer_moved((0.0, 0.0), at(0));
        assert_eq!(
            cat.pointer_moved((4000.0, -4000.0), at(0)),
            vec![offset(10, -6)]
        );
        assert_eq!(
            cat.pointer_moved((3920.0, -4000.0), at(0)),
            vec![offset(0, -6)]
        );
    }

    #[test]
    fn a_tiny_pointer_move_sends_nothing() {
        let mut cat = cat();
        cat.pointer_moved((500.0, 500.0), at(0));
        assert_eq!(cat.pointer_moved((501.0, 500.0), at(0)), vec![]);
    }

    #[test]
    fn moving_the_pointer_wakes_the_cat() {
        let mut cat = cat();
        cat.tick(at(30));
        assert_eq!(
            cat.pointer_moved((1.0, 1.0), at(40)),
            vec![Reaction::WakeUp]
        );
    }

    #[test]
    fn a_click_presses_the_same_button() {
        assert_eq!(
            cat().clicked(Button::Right, at(0)),
            vec![Reaction::Click(Button::Right)]
        );
        let mut sleeping = cat();
        sleeping.tick(at(30));
        assert_eq!(
            sleeping.clicked(Button::Left, at(40)),
            vec![Reaction::WakeUp, Reaction::Click(Button::Left)]
        );
    }

    #[test]
    fn petting_an_awake_cat_is_activity() {
        let mut cat = cat();
        assert_eq!(cat.pet(at(20)), Some(Reaction::Petted));
        assert_eq!(cat.tick(at(30)), None);
    }

    #[test]
    fn a_sleeping_cat_is_not_petted_awake() {
        let mut cat = cat();
        cat.tick(at(30));
        assert_eq!(cat.pet(at(31)), None);
    }

    #[test]
    fn can_be_sent_to_sleep_once() {
        let mut cat = cat();
        assert_eq!(cat.nap(), Some(Reaction::FallAsleep));
        assert_eq!(cat.nap(), None);
        assert_eq!(cat.activity(at(1)), Some(Reaction::WakeUp));
    }

    fn looking(x: i8, y: i8) -> Reaction {
        Reaction::Looked(Offset { x, y })
    }

    #[test]
    fn the_eyes_follow_the_pointer_around_the_cat() {
        let mut cat = cat();
        cat.placed_at((1000.0, 500.0));
        assert!(
            cat.pointer_moved((0.0, 500.0), at(0))
                .contains(&looking(-3, 0))
        );
        assert!(
            cat.pointer_moved((2000.0, 2000.0), at(0))
                .contains(&looking(3, 2))
        );
    }

    #[test]
    fn the_eyes_look_ahead_until_the_cat_knows_where_it_is() {
        let reactions = cat().pointer_moved((0.0, 0.0), at(0));
        assert!(reactions.is_empty());
    }

    #[test]
    fn the_eyes_send_nothing_while_the_gaze_is_the_same() {
        let mut cat = cat();
        cat.placed_at((0.0, 0.0));
        cat.pointer_moved((900.0, 0.0), at(0));
        let again = cat.pointer_moved((900.0, 1.0), at(0));
        assert!(
            !again
                .iter()
                .any(|reaction| matches!(reaction, Reaction::Looked(_)))
        );
    }
}

//! Global keyboard and mouse listener. Key names go to the core and nowhere else:
//! never log or store them here.

use std::thread;

use miau_core::Button;
use rdev::{Event, EventType};
use tauri::AppHandle;

use crate::{LiveCat, show};

pub(crate) fn start(app: AppHandle, live: LiveCat) {
    thread::spawn(move || {
        let listening = rdev::listen(move |event| react(&app, &live, event));
        if let Err(error) = listening {
            eprintln!("miau: cannot read the keyboard: {error:?}");
        }
    });
}

fn react(app: &AppHandle, live: &LiveCat, event: Event) {
    let reactions: Vec<_> = {
        let (mut cat, now) = live.lock();
        match event.event_type {
            EventType::KeyPress(key) => cat.key_pressed(&format!("{key:?}"), now),
            EventType::KeyRelease(_) => return,
            EventType::MouseMove { x, y } => cat.pointer_moved((x, y), now),
            EventType::ButtonPress(rdev::Button::Left) => cat.clicked(Button::Left, now),
            EventType::ButtonPress(rdev::Button::Right) => cat.clicked(Button::Right, now),
            _ => cat.activity(now).into_iter().collect(),
        }
    };
    for reaction in reactions {
        show(app, reaction);
    }
}

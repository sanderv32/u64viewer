use std::collections::BTreeSet;

use lib::keyboard::{
    C64Key, InputBatch, InputEvent, KeyEvent, Transition, build_batch, desired_held, from_char,
    handled_by_matrix,
};
use minifb::Key;

fn json(events: &[InputEvent]) -> String {
    serde_json::to_string(&InputBatch { events }).unwrap()
}

#[test]
fn test_keyboard_event_json_shape() {
    let events = [InputEvent::Keyboard {
        transition: Transition::Tap,
        inputs: vec![C64Key::LeftShift, C64Key::Digit2],
    }];
    assert_eq!(
        json(&events),
        r#"{"events":[{"kind":"keyboard","transition":"tap","inputs":["left_shift","2"]}]}"#
    );
}

#[test]
fn test_release_all_json_shape() {
    assert_eq!(
        json(&[InputEvent::ReleaseAll]),
        r#"{"events":[{"kind":"release_all"}]}"#
    );
}

#[test]
fn test_key_names_match_api() {
    let names = serde_json::to_string(&[
        C64Key::InstDel,
        C64Key::CursorUpDown,
        C64Key::CursorLeftRight,
        C64Key::ClrHome,
        C64Key::RunStop,
        C64Key::ArrowLeft,
        C64Key::Commodore,
        C64Key::Digit0,
    ])
    .unwrap();
    assert_eq!(
        names,
        r#"["inst_del","cursor_up_down","cursor_left_right","clr_home","run_stop","arrow_left","commodore","0"]"#
    );
}

#[test]
fn test_from_char() {
    assert_eq!(from_char('"'), Some(&[C64Key::LeftShift, C64Key::Digit2][..]));
    assert_eq!(from_char('*'), Some(&[C64Key::Star][..]));
    assert_eq!(from_char('<'), Some(&[C64Key::LeftShift, C64Key::Comma][..]));
    assert_eq!(from_char('9'), Some(&[C64Key::Digit9][..]));
    assert_eq!(from_char('~'), None);
}

#[test]
fn test_letters_and_space_left_to_matrix() {
    assert!(handled_by_matrix('a'));
    assert!(handled_by_matrix('Z'));
    assert!(handled_by_matrix(' '));
    assert!(!handled_by_matrix('1'));
    assert!(!handled_by_matrix('*'));
}

#[test]
fn test_desired_held_union() {
    let held = desired_held(&[Key::F2, Key::LeftShift]);
    assert_eq!(held, BTreeSet::from([C64Key::LeftShift, C64Key::F1]));

    // Letting go of F2 while Shift is still down keeps left_shift held
    let held = desired_held(&[Key::LeftShift]);
    assert_eq!(held, BTreeSet::from([C64Key::LeftShift]));
}

#[test]
fn test_desired_held_ignores_digits_and_unmapped() {
    assert!(desired_held(&[Key::Key1, Key::Escape, Key::PageUp]).is_empty());
}

#[test]
fn test_tap_without_shift_is_plain() {
    let mut held = BTreeSet::new();
    let events = build_batch(&mut held, [KeyEvent::Tap(&[C64Key::Star])]);
    assert_eq!(
        events,
        vec![InputEvent::Keyboard {
            transition: Transition::Tap,
            inputs: vec![C64Key::Star],
        }]
    );
}

#[test]
fn test_tap_while_shift_held_releases_and_repressed_shift() {
    let mut held = BTreeSet::new();
    let events = build_batch(
        &mut held,
        [
            KeyEvent::Press(C64Key::LeftShift),
            KeyEvent::Tap(&[C64Key::Star]),
        ],
    );
    assert_eq!(
        events,
        vec![
            InputEvent::Keyboard {
                transition: Transition::Press,
                inputs: vec![C64Key::LeftShift],
            },
            InputEvent::Keyboard {
                transition: Transition::Release,
                inputs: vec![C64Key::LeftShift],
            },
            InputEvent::Keyboard {
                transition: Transition::Tap,
                inputs: vec![C64Key::Star],
            },
            InputEvent::Keyboard {
                transition: Transition::Press,
                inputs: vec![C64Key::LeftShift],
            },
        ]
    );
    assert_eq!(held, BTreeSet::from([C64Key::LeftShift]));
}

#[test]
fn test_press_release_tracks_held_and_skips_duplicates() {
    let mut held = BTreeSet::new();
    let events = build_batch(
        &mut held,
        [
            KeyEvent::Press(C64Key::A),
            KeyEvent::Press(C64Key::A),
            KeyEvent::Release(C64Key::A),
            KeyEvent::Release(C64Key::A),
        ],
    );
    assert_eq!(events.len(), 2);
    assert!(held.is_empty());
}

#[test]
fn test_release_all_clears_held() {
    let mut held = BTreeSet::from([C64Key::A, C64Key::LeftShift]);
    let events = build_batch(&mut held, [KeyEvent::ReleaseAll]);
    assert_eq!(events, vec![InputEvent::ReleaseAll]);
    assert!(held.is_empty());
}

#[test]
fn test_restore_is_tapped_alone() {
    let mut held = BTreeSet::new();
    let events = build_batch(&mut held, [KeyEvent::Restore]);
    assert_eq!(
        events,
        vec![InputEvent::Keyboard {
            transition: Transition::Tap,
            inputs: vec![C64Key::Restore],
        }]
    );
}

use std::time::Duration;

use clione::prelude::*;
use clione::{DefaultRenderPlugin, clione_core::CorePlugins};
use doko_dot::quiz::Outcome;
use doko_dot::{CONTENT_SIZE, DokoDotPlugin, Quiz, Screen};

const SEED: u64 = 2026;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(CorePlugins)
        .add_plugins(DefaultRenderPlugin {
            output_frame_size: CONTENT_SIZE,
        })
        .add_plugins(InputPlugin)
        .add_plugins(DokoDotPlugin {
            screen: CONTENT_SIZE,
            seed: SEED,
        });
    tick(&mut app, 0.0);
    app
}

fn tick(app: &mut App, seconds: f32) {
    app.update_with_delta(Duration::from_secs_f32(seconds));
}

fn send_key(app: &mut App, key: Key, state: ButtonState) {
    app.world_mut()
        .send_message(InputEvent::Keyboard(KeyboardEvent {
            key,
            key_code: None,
            modifiers: KeyboardModifiers::default(),
            state,
        }));
}

fn press(app: &mut App, key: Key) {
    press_with_delta(app, key, 0.0);
}

fn press_with_delta(app: &mut App, key: Key, seconds: f32) {
    for (state, delta) in [
        (ButtonState::Pressed, seconds),
        (ButtonState::Released, 0.0),
    ] {
        send_key(app, key, state);
        tick(app, delta);
    }
}

fn screen_text(app: &App) -> String {
    let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
    let mut text = String::new();
    let mut row = 0;
    for (point, cell) in frame.iter() {
        if point.y != row {
            text.push('\n');
            row = point.y;
        }
        text.push(cell.glyph.unwrap_or(' '));
    }
    text
}

fn screen(app: &App) -> Screen {
    *app.world().resource::<State<Screen>>().unwrap().get()
}

fn quiz(app: &App) -> &Quiz {
    app.world().resource::<Quiz>().unwrap()
}

fn key_for(app: &App, correct: bool) -> Key {
    let round = quiz(app).round().unwrap();
    let index = round
        .choices()
        .iter()
        .position(|choice| (*choice == round.answer()) == correct)
        .unwrap();
    Key::Char(char::from(b'1' + index as u8))
}

// game.rs の LAND と LAND_MISSED の色で塗られたセルを数える
fn painted_cells(app: &App) -> usize {
    let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
    frame
        .iter()
        .filter(|(_, cell)| {
            matches!(
                cell.background,
                Color::Rgb {
                    r: 110,
                    g: 190,
                    b: 120
                } | Color::Rgb {
                    r: 230,
                    g: 170,
                    b: 80
                }
            )
        })
        .count()
}

fn start(app: &mut App) {
    press(app, Key::Enter);
    tick(app, 0.0);
    assert_eq!(screen(app), Screen::Playing);
    assert!(quiz(app).round().is_some());
}

#[test]
fn title_screen_explains_how_to_start() {
    let app = app();
    assert_eq!(screen(&app), Screen::Title);
    let text = screen_text(&app);
    assert!(text.contains("Press Enter to start"), "{text}");
    assert!(text.contains("CC BY 4.0"));
}

#[test]
fn the_shape_appears_from_the_top_over_60_seconds() {
    let mut app = app();
    start(&mut app);
    let round = quiz(&app).round().unwrap();
    let land = quiz(&app).prefectures()[round.answer()].shape.land_count();
    assert_eq!(painted_cells(&app), 0);

    tick(&mut app, 30.0);
    let half = painted_cells(&app);
    assert_eq!(half, land / 2);
    assert!(screen_text(&app).contains("Time 30 s"));

    tick(&mut app, 30.0);
    tick(&mut app, 0.0);
    assert_eq!(screen(&app), Screen::Result);
    assert_eq!(painted_cells(&app), land);
    assert!(screen_text(&app).contains("Time up."));
}

#[test]
fn a_correct_answer_counts_only_before_the_deadline() {
    for (delta, expected) in [
        (0.125, Outcome::Correct { score: 1 }),
        (0.25, Outcome::TimeUp),
        (0.375, Outcome::TimeUp),
    ] {
        let mut app = app();
        start(&mut app);
        tick(&mut app, 59.75);
        let key = key_for(&app, true);
        press_with_delta(&mut app, key, delta);
        assert_eq!(
            quiz(&app).round().unwrap().outcome(),
            Some(expected),
            "delta={delta}"
        );
    }
}

#[test]
fn a_correct_answer_scores_the_seconds_left() {
    let mut app = app();
    start(&mut app);
    tick(&mut app, 12.5);
    let key = key_for(&app, true);
    press(&mut app, key);
    assert_eq!(screen(&app), Screen::Result);
    assert_eq!(
        quiz(&app).round().unwrap().outcome(),
        Some(Outcome::Correct { score: 48 })
    );
    let text = screen_text(&app);
    assert!(text.contains("Correct!"), "{text}");
    assert!(text.contains("Score: 48"));
}

#[test]
fn a_wrong_answer_shows_the_correct_name_and_back_to_title() {
    let mut app = app();
    start(&mut app);
    let answer = {
        let quiz = quiz(&app);
        quiz.prefectures()[quiz.round().unwrap().answer()]
            .name_en
            .clone()
    };
    let key = key_for(&app, false);
    press(&mut app, key);
    let text = screen_text(&app);
    assert!(text.contains("Wrong."), "{text}");
    let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
    assert!(frame.iter().any(|(_, cell)| cell.background
        == Color::Rgb {
            r: 230,
            g: 170,
            b: 80
        }));
    assert!(text.contains(&format!("It was {answer}.")));
    assert!(text.contains("<- answer"));

    press(&mut app, Key::Enter);
    tick(&mut app, 0.0);
    assert_eq!(screen(&app), Screen::Title);
    assert!(quiz(&app).round().is_none());
    assert_eq!(painted_cells(&app), 0);
}

#[test]
fn q_quits() {
    let mut app = app();
    press(&mut app, Key::Char('q'));
    assert!(app.world().resource::<AppExit>().unwrap().is_requested());
}

#[test]
fn the_first_answer_in_a_frame_wins() {
    let mut app = app();
    start(&mut app);
    let round = quiz(&app).round().unwrap();
    let expected = if round.choices()[3] == round.answer() {
        Outcome::Correct { score: 60 }
    } else {
        Outcome::Wrong { chosen: 3 }
    };
    for key in ['4', '1'] {
        send_key(&mut app, Key::Char(key), ButtonState::Pressed);
    }
    tick(&mut app, 0.0);
    assert_eq!(quiz(&app).round().unwrap().outcome(), Some(expected));
}

fn tap(app: &mut App, key: Key) {
    send_key(app, key, ButtonState::Pressed);
    send_key(app, key, ButtonState::Released);
    tick(app, 0.0);
    tick(app, 0.0);
}

#[test]
fn quick_taps_start_answer_and_return_to_title() {
    let mut app = app();
    tap(&mut app, Key::Enter);
    assert_eq!(screen(&app), Screen::Playing);
    let key = key_for(&app, true);
    tap(&mut app, key);
    assert_eq!(screen(&app), Screen::Result);
    assert_eq!(
        quiz(&app).round().unwrap().outcome(),
        Some(Outcome::Correct { score: 60 })
    );
    tap(&mut app, Key::Enter);
    assert_eq!(screen(&app), Screen::Title);
}

#[test]
fn quick_taps_of_quit_keys_request_exit() {
    for key in [Key::Char('q'), Key::Escape] {
        let mut app = app();
        tap(&mut app, key);
        assert!(app.world().resource::<AppExit>().unwrap().is_requested());
    }
}

#[test]
fn the_round_times_out_on_the_600th_100ms_frame() {
    let mut app = app();
    start(&mut app);
    let frame = Duration::from_millis(100);
    for _ in 0..599 {
        app.update_with_delta(frame);
    }
    assert_eq!(quiz(&app).round().unwrap().outcome(), None);
    app.update_with_delta(frame);
    assert_eq!(quiz(&app).round().unwrap().outcome(), Some(Outcome::TimeUp));
    assert!(screen_text(&app).contains("Time up."));
}

#[test]
fn the_display_and_score_round_up_even_one_nanosecond_over_a_second() {
    let mut app = app();
    start(&mut app);
    app.update_with_delta(Duration::from_secs(59) - Duration::from_nanos(1));
    assert!(screen_text(&app).contains("Time  2 s"));
    let key = key_for(&app, true);
    press(&mut app, key);
    assert_eq!(
        quiz(&app).round().unwrap().outcome(),
        Some(Outcome::Correct { score: 2 })
    );
}

fn resize(app: &mut App, size: Size) {
    app.world_mut().send_message(InputEvent::Resize(size));
    tick(app, 0.0);
    assert_eq!(
        app.world().resource::<OutputFrame>().unwrap().frame.size(),
        size
    );
}

#[test]
fn resizing_recenters_the_game_without_resetting_the_round() {
    let mut app = app();
    start(&mut app);
    tick(&mut app, 30.0);
    let original = screen_text(&app);
    let painted = painted_cells(&app);
    app.world_mut()
        .send_message(InputEvent::Resize(Size::new(100, 40)));
    resize(&mut app, Size::new(81, 27));
    let text = screen_text(&app);
    assert!(text.lines().nth(2).unwrap().starts_with("        doko-dot"));
    let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
    let border = Color::Rgb {
        r: 110,
        g: 120,
        b: 140,
    };
    let border_points: Vec<_> = frame
        .iter()
        .filter(|(_, cell)| cell.background == border)
        .map(|(point, _)| point)
        .collect();
    let first = border_points.first().unwrap();
    let last = border_points.last().unwrap();
    assert_eq!(first.x + last.x, 2 * (7 + 18) - 1);
    assert_eq!(first.y + last.y, 2 * (2 + 10));
    assert_eq!(painted_cells(&app), painted);
    resize(&mut app, CONTENT_SIZE);
    assert_eq!(screen_text(&app), original);
    assert_eq!(painted_cells(&app), painted);
}

#[test]
fn an_undersized_terminal_pauses_the_round_until_it_fits_again() {
    let mut app = app();
    start(&mut app);
    tick(&mut app, 10.0);
    let original = screen_text(&app);
    for size in [Size::new(65, 22), Size::new(66, 21)] {
        resize(&mut app, size);
        let text = screen_text(&app);
        assert!(text.contains("66x22"));
        assert!(!text.contains("doko-dot"));
        assert_eq!(painted_cells(&app), 0);
        press(&mut app, Key::Char('1'));
        tick(&mut app, 60.0);
    }
    resize(&mut app, CONTENT_SIZE);
    assert_eq!(screen_text(&app), original);
    tick(&mut app, 1.0);
    assert!(screen_text(&app).contains("Time 49 s"));
}

#[test]
fn a_tiny_terminal_still_allows_quitting() {
    let mut app = app();
    resize(&mut app, Size::new(1, 1));
    tap(&mut app, Key::Enter);
    assert_eq!(screen(&app), Screen::Title);
    tap(&mut app, Key::Escape);
    assert!(app.world().resource::<AppExit>().unwrap().is_requested());
}

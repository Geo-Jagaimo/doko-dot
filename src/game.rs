use clione::clione_render::Camera;
use clione::prelude::*;

use crate::data::{self, Prefecture, SHAPE_COLS, SHAPE_ROWS};
use crate::quiz::{Outcome, Round};
use crate::rng::Rng;

pub const CONTENT_SIZE: Size = Size::new(66, 22);

// 枠の中心を固定し、地図のセル数を変えずに端末の文字比率に合わせる。
const FRAME_CENTER: (i32, i32) = (18, 10);
const PANEL_COL: i32 = 37;
const PANEL_FIRST_ROW: i32 = 3;
const PANEL_ROWS: usize = 12;

const SEA: Color = rgb(16, 32, 56);
const LAND: Color = rgb(110, 190, 120);
const LAND_MISSED: Color = rgb(230, 170, 80);
const FRAME: Color = rgb(110, 120, 140);
const ACCENT: Color = rgb(255, 215, 90);
const GOOD: Color = rgb(120, 220, 130);
const BAD: Color = rgb(240, 120, 110);
const QUIET: Color = rgb(140, 145, 160);

// CC BY 4.0 の出典表示。全角は列がずれるので英語で書く
const ATTRIBUTION: &str = "Map: MLIT National Land Numerical Information (N03), CC BY 4.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
    Result,
}

pub struct Quiz {
    prefectures: Vec<Prefecture>,
    land_counts: Vec<usize>,
    rng: Rng,
    round: Option<Round>,
}

impl Quiz {
    pub fn round(&self) -> Option<&Round> {
        self.round.as_ref()
    }

    pub fn prefectures(&self) -> &[Prefecture] {
        &self.prefectures
    }
}

pub struct DokoDotPlugin {
    pub screen: Size,
    pub seed: u64,
}

const NOTICE_LAYER: Layer = Layer(1);

fn fits(screen: Size) -> bool {
    screen.width >= CONTENT_SIZE.width && screen.height >= CONTENT_SIZE.height
}

fn game_camera(screen: Size) -> Camera {
    if !fits(screen) {
        return Camera {
            target_rect: Rect::new(Vec2i::new(0, 0), screen),
            layer: [NOTICE_LAYER].into(),
            ..Camera::default()
        };
    }
    let origin = Vec2i::new(
        i32::from(screen.width.saturating_sub(CONTENT_SIZE.width) / 2),
        i32::from(screen.height.saturating_sub(CONTENT_SIZE.height) / 2),
    );
    Camera {
        target_rect: Rect::new(origin, CONTENT_SIZE),
        ..Camera::default()
    }
}

struct View {
    camera: Entity,
    screen: Size,
    frame: Entity,
    shape: Entity,
    header_left: Entity,
    header_right: Entity,
    panel: Vec<Entity>,
    footer: Entity,
    // 形は（正解, 表示した数, 結末が出たか）が変わったときだけ描き直す
    drawn: Option<(usize, usize, bool)>,
}

impl Plugin for DokoDotPlugin {
    fn build(&self, app: &mut App) {
        let prefectures = match data::load() {
            Ok(prefectures) => prefectures,
            Err(error) => {
                app.insert_resource(error);
                if let Some(exit) = app.world_mut().resource_mut::<AppExit>() {
                    exit.request();
                }
                return;
            }
        };
        let land_counts = prefectures
            .iter()
            .map(|prefecture| prefecture.shape.land_count())
            .collect();
        let world = app.world_mut();
        let camera = spawn_at(world, Vec2i::new(0, 0), game_camera(self.screen));
        let mut notice = TextSprite::new(&format!(
            "{}x{} required - resize terminal or press q to quit",
            CONTENT_SIZE.width, CONTENT_SIZE.height
        ));
        notice.layer = NOTICE_LAYER;
        notice.foreground_color = ACCENT;
        notice.update_cells_cache();
        spawn_at(world, Vec2i::new(0, 0), notice);
        let center = Vec2i::new(FRAME_CENTER.0, FRAME_CENTER.1);
        let frame = spawn_at(world, center, frame_sprite(terminal_frame_size()));
        let shape = spawn_at(
            world,
            center - Vec2i::new(SHAPE_COLS as i32 / 2, SHAPE_ROWS as i32 / 2),
            CellsSprite {
                cells: vec![Cell::new(' ').background(SEA); SHAPE_COLS * SHAPE_ROWS],
                size: Size::new(SHAPE_COLS as u16, SHAPE_ROWS as u16),
                priority: 1,
                center: Vec2::new(0.0, 0.0),
                layer: Layer(0),
                active: true,
            },
        );
        let header_left = spawn_text(world, Vec2i::new(0, 0));
        let header_right = spawn_text(world, Vec2i::new(PANEL_COL, 0));
        let panel = (0..PANEL_ROWS as i32)
            .map(|row| spawn_text(world, Vec2i::new(PANEL_COL, PANEL_FIRST_ROW + row)))
            .collect();
        let footer = spawn_text(world, Vec2i::new(0, 20));
        let attribution = spawn_text(world, Vec2i::new(0, 21));
        set_text(world, attribution, ATTRIBUTION, QUIET);

        world.insert_resource(View {
            camera,
            screen: self.screen,
            frame,
            shape,
            header_left,
            header_right,
            panel,
            footer,
            drawn: None,
        });
        world.insert_resource(Quiz {
            prefectures,
            land_counts,
            rng: Rng::new(self.seed),
            round: None,
        });

        init_state(app, Screen::Title);
        app.add_systems(OnEnter(Screen::Title), |world: &mut World| {
            if let Some(quiz) = world.resource_mut::<Quiz>() {
                quiz.round = None;
            }
        });
        // State の遷移は次の tick の頭で処理されるので、Enter を押した tick では round がまだ None
        app.add_systems(OnEnter(Screen::Playing), |world: &mut World| {
            if let Some(quiz) = world.resource_mut::<Quiz>() {
                quiz.round = Some(Round::new(&quiz.land_counts, &mut quiz.rng));
            }
        });
        app.add_systems(ScheduleStage::Update, play);
        app.add_systems(ScheduleStage::Update, draw);
    }
}

fn play(world: &mut SystemContext<'_>) {
    let mut resize = None;
    let mut quit = false;
    let mut enter = false;
    let mut chosen = None;
    // 同じフレームでキーが離されても、押された順に入力を拾う。
    if let Some(mut reader) = world.message_reader::<InputEvent>() {
        for event in reader.read() {
            match event {
                InputEvent::Resize(size) => resize = Some(*size),
                InputEvent::Quit => quit = true,
                InputEvent::Keyboard(KeyboardEvent {
                    key,
                    state: ButtonState::Pressed,
                    ..
                }) => match key {
                    Key::Char('q') | Key::Escape => quit = true,
                    Key::Enter => enter = true,
                    Key::Char(digit @ '1'..='4') if chosen.is_none() => {
                        chosen = Some(usize::from(*digit as u8 - b'1'));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    if quit && let Some(exit) = world.resource_mut::<AppExit>() {
        exit.request();
        return;
    }
    let Some(view) = world.resource_mut::<View>() else {
        return;
    };
    let was_paused = !fits(view.screen);
    if resize.is_some() {
        let size = terminal_frame_size();
        if let Some(frame) = world.query_mut::<&mut CellsSprite>().get_mut(view.frame)
            && frame.size != size
        {
            *frame = frame_sprite(size);
        }
    }
    if let Some(screen) = resize
        && view.screen != screen
    {
        view.screen = screen;
        if let Some(output) = world.resource_mut::<OutputFrame>() {
            *output = OutputFrame::new(screen);
        }
        if let Some(camera) = world.query_mut::<&mut Camera>().get_mut(view.camera) {
            *camera = game_camera(screen);
        }
    }
    if !fits(view.screen) || was_paused {
        return;
    }
    let delta = world
        .resource::<Time>()
        .map(|time| time.delta())
        .unwrap_or_default();

    let Some(state) = world.resource_mut::<State<Screen>>() else {
        return;
    };
    let next = match *state.get() {
        Screen::Title => enter.then_some(Screen::Playing),
        Screen::Result => enter.then_some(Screen::Title),
        Screen::Playing => world
            .resource_mut::<Quiz>()
            .and_then(|quiz| quiz.round.as_mut())
            .and_then(|round| {
                round.advance(delta);
                if let Some(choice) = chosen {
                    round.choose(choice);
                }
                round.outcome().map(|_| Screen::Result)
            }),
    };
    if let Some(next) = next {
        state.set(next);
    }
}

fn draw(world: &mut World) {
    let Some(screen) = world.resource::<State<Screen>>().map(|state| *state.get()) else {
        return;
    };
    let Some(quiz) = world.resource::<Quiz>() else {
        return;
    };
    let Some(view) = world.resource::<View>() else {
        return;
    };
    let round = quiz.round.as_ref();
    let lines = match (round, screen) {
        (Some(round), Screen::Playing | Screen::Result) => round_lines(quiz, round),
        _ => title_lines(),
    };
    let key = round.map(|round| (round.answer(), round.revealed(), round.outcome().is_some()));
    let header_left = view.header_left;
    let header_right = view.header_right;
    let footer = view.footer;
    let panel = view.panel.clone();
    if key != view.drawn {
        let cells = match round {
            Some(round) => shape_cells(&quiz.prefectures[round.answer()], round),
            None => empty_shape(),
        };
        if let Some(sprite) = world.get_mut::<CellsSprite>(view.shape) {
            sprite.cells = cells;
            if let Some(view) = world.resource_mut::<View>() {
                view.drawn = key;
            }
        }
    }

    set_text(
        world,
        header_left,
        concat!(" doko-dot v", env!("CARGO_PKG_VERSION")),
        ACCENT,
    );
    set_text(world, header_right, &lines.header, lines.header_color);
    set_text(world, footer, &lines.footer, QUIET);
    for (index, entity) in panel.into_iter().enumerate() {
        let (text, color) = lines
            .panel
            .get(index)
            .cloned()
            .unwrap_or((String::new(), Color::Default));
        set_text(world, entity, &text, color);
    }
}

struct Lines {
    header: String,
    header_color: Color,
    panel: Vec<(String, Color)>,
    footer: String,
}

fn title_lines() -> Lines {
    let plain = |text: &str| (text.to_owned(), Color::Default);
    Lines {
        header: String::new(),
        header_color: Color::Default,
        panel: vec![
            ("Which prefecture is this?".to_owned(), ACCENT),
            plain(""),
            plain("A silhouette appears row by"),
            plain("row and is complete in 60 s."),
            plain(""),
            plain("Answer once with keys 1-4."),
            plain("Score = seconds left."),
            plain(""),
            ("Press Enter to start".to_owned(), GOOD),
        ],
        footer: " Enter: start   q: quit".to_owned(),
    }
}

fn round_lines(quiz: &Quiz, round: &Round) -> Lines {
    let name = |index: usize| quiz.prefectures[index].name_en.as_str();
    let outcome = round.outcome();
    let mut panel = vec![
        ("Which prefecture is this?".to_owned(), ACCENT),
        (String::new(), Color::Default),
    ];
    for (number, choice) in round.choices().into_iter().enumerate() {
        let mut text = format!("[{}] {}", number + 1, name(choice));
        let mut color = Color::Default;
        if outcome.is_some() && choice == round.answer() {
            text.push_str("  <- answer");
            color = GOOD;
        } else if outcome == Some(Outcome::Wrong { chosen: number }) {
            text.push_str("  x");
            color = BAD;
        }
        panel.push((text, color));
    }
    panel.push((String::new(), Color::Default));
    let answer = name(round.answer());
    let (header, header_color, footer) = match outcome {
        None => (
            format!("Time {:>2} s", round.remaining_seconds_ceil()),
            Color::Default,
            " 1-4: answer   q: quit",
        ),
        Some(Outcome::Correct { score }) => {
            panel.push((format!("Correct! It is {answer}."), GOOD));
            panel.push((format!("Score: {score}"), ACCENT));
            (format!("Score {score}"), ACCENT, " Enter: title   q: quit")
        }
        Some(Outcome::Wrong { .. }) => {
            panel.push(("Wrong.".to_owned(), BAD));
            panel.push((format!("It was {answer}."), Color::Default));
            (
                "Score 0".to_owned(),
                Color::Default,
                " Enter: title   q: quit",
            )
        }
        Some(Outcome::TimeUp) => {
            panel.push(("Time up.".to_owned(), BAD));
            panel.push((format!("It was {answer}."), Color::Default));
            (
                "Score 0".to_owned(),
                Color::Default,
                " Enter: title   q: quit",
            )
        }
    };
    Lines {
        header,
        header_color,
        panel,
        footer: footer.to_owned(),
    }
}

fn shape_cells(prefecture: &Prefecture, round: &Round) -> Vec<Cell> {
    #[cfg(test)]
    tests::SHAPE_BUILDS.set(tests::SHAPE_BUILDS.get() + 1);
    let shape = &prefecture.shape;
    let offset_x = (SHAPE_COLS - shape.width()) / 2;
    let offset_y = (SHAPE_ROWS - shape.height()) / 2;
    let color = match round.outcome() {
        Some(Outcome::Wrong { .. } | Outcome::TimeUp) => LAND_MISSED,
        _ => LAND,
    };
    let mut cells = empty_shape();
    for (column, row) in shape.land_cells().into_iter().take(round.revealed()) {
        cells[(offset_y + row) * SHAPE_COLS + offset_x + column] = Cell::new(' ').background(color);
    }
    cells
}

fn empty_shape() -> Vec<Cell> {
    vec![Cell::new(' ').background(SEA); SHAPE_COLS * SHAPE_ROWS]
}

fn terminal_frame_size() -> Size {
    let ratio = crossterm::terminal::window_size()
        .ok()
        .filter(|w| w.width > 0 && w.height > 0 && w.rows > 0 && w.columns > 0)
        .map_or(2.0, |w| {
            (f64::from(w.height) / f64::from(w.rows)) / (f64::from(w.width) / f64::from(w.columns))
        });
    frame_size(ratio)
}

fn frame_size(cell_height_over_width: f64) -> Size {
    // 左右・上下の余白を対称にし、説明欄とフッターに収まる候補から選ぶ。
    let mut best = Size::new(34, 17);
    let mut error = f64::INFINITY;
    for height in [17, 19] {
        for width in [32, 34, 36] {
            let ratio = f64::from(width) / f64::from(height);
            let diff = (ratio - cell_height_over_width).abs();
            if diff < error {
                error = diff;
                best = Size::new(width, height);
            }
        }
    }
    best
}

fn frame_sprite(size: Size) -> CellsSprite {
    let (width, height) = (size.width, size.height);
    let side = (width - SHAPE_COLS as u16).min(4) / 2;
    let cells = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| {
            let edge = x < side || x >= width - side || y == 0 || y == height - 1;
            Cell::new(' ').background(if edge { FRAME } else { SEA })
        })
        .collect();
    CellsSprite {
        cells,
        size,
        priority: 0,
        center: Vec2::new(f32::from(width / 2), f32::from(height / 2)),
        layer: Layer(0),
        active: true,
    }
}

fn spawn_at<T: Send + Sync + 'static>(world: &mut World, position: Vec2i, component: T) -> Entity {
    let entity = world.spawn();
    world.insert(entity, component);
    world.insert(
        entity,
        Transform::from_translation(Vec2::new(position.x as f32, position.y as f32)),
    );
    entity
}

fn spawn_text(world: &mut World, position: Vec2i) -> Entity {
    let mut sprite = TextSprite::new("");
    // TextSprite は update_cells_cache を呼ぶまで何も表示されない
    sprite.update_cells_cache();
    spawn_at(world, position, sprite)
}

fn set_text(world: &mut World, entity: Entity, text: &str, color: Color) {
    if let Some(sprite) = world.get_mut::<TextSprite>(entity)
        && (sprite.text != text || sprite.foreground_color != color)
    {
        sprite.text = text.to_owned();
        sprite.foreground_color = color;
        sprite.update_cells_cache();
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    thread_local! {
        pub(super) static SHAPE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    #[test]
    fn frame_tracks_terminal_cell_proportions() {
        assert_eq!(frame_size(2.0), Size::new(34, 17));
        assert_eq!(frame_size(1.8), Size::new(34, 19));
        assert_eq!(frame_size(1.0), Size::new(32, 19));
        assert_eq!(frame_size(3.0), Size::new(36, 17));
    }

    #[test]
    fn unchanged_frames_reuse_the_silhouette() {
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(DokoDotPlugin {
                screen: CONTENT_SIZE,
                seed: 2026,
            });
        app.update_with_delta(Duration::ZERO);
        app.world_mut()
            .resource_mut::<State<Screen>>()
            .unwrap()
            .set(Screen::Playing);

        SHAPE_BUILDS.set(0);
        for (seconds, builds) in [(0, 1), (30, 2), (30, 3)] {
            app.update_with_delta(Duration::from_secs(seconds));
            app.update_with_delta(Duration::ZERO);
            assert_eq!(SHAPE_BUILDS.get(), builds);
        }
    }
}

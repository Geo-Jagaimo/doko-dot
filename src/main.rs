use std::process::ExitCode;
use std::time::{Duration, Instant};

use clione::prelude::*;
use doko_dot::{CONTENT_SIZE, DokoDotPlugin};

// App::run は待たずにループし続けるので、Render で 1 フレームぶん待つ（約 30 fps）
const FRAME: Duration = Duration::from_millis(33);

struct FrameClock(Instant);

fn main() -> ExitCode {
    let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
    if width < CONTENT_SIZE.width || height < CONTENT_SIZE.height {
        eprintln!(
            "端末が小さすぎます（{width}x{height}）。{}x{} 以上に広げてください。",
            CONTENT_SIZE.width, CONTENT_SIZE.height
        );
        return ExitCode::FAILURE;
    }
    let screen = Size::new(width, height);
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64);

    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: screen,
    })
    .add_plugins(DokoDotPlugin { screen, seed })
    .insert_resource(FrameClock(Instant::now()))
    .add_systems(ScheduleStage::Render, |world: &mut World| {
        if let Some(clock) = world.resource_mut::<FrameClock>() {
            if let Some(rest) = FRAME.checked_sub(clock.0.elapsed()) {
                std::thread::sleep(rest);
            }
            clock.0 = Instant::now();
        }
    });
    if let Some(error) = app.world().resource::<doko_dot::data::DataError>() {
        eprintln!("同梱の都道府県データを読み込めません。{error}");
        return ExitCode::FAILURE;
    }
    app.run();
    ExitCode::SUCCESS
}

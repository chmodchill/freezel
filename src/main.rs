use iced::Font;
use iced_layershell::Error;
use iced_layershell::application;
use iced_layershell::reexport::Anchor;
use iced_layershell::settings::{LayerShellSettings, Settings};
use lucide_icons::LUCIDE_FONT_BYTES;

use std::borrow::Cow;

mod app;
mod panel;
mod widgets;

use app::App;

const JETBRAINS_MONO: Font = Font::with_name("JetBrains Mono");

fn main() -> Result<(), Error> {
    application(
        || App::new(),
        || String::from("freezel"),
        App::update,
        App::view,
    )
    .style(App::style)
    .subscription(App::subscription)
    .settings(Settings {
        layer_settings: LayerShellSettings {
            size: Some((0, 40)),
            exclusive_zone: 40,
            anchor: Anchor::Top | Anchor::Left | Anchor::Right,
            ..Default::default()
        },
        antialiasing: true,
        fonts: vec![
            Cow::Borrowed(include_bytes!("../fonts/JetBrainsMono-Regular.ttf")),
            LUCIDE_FONT_BYTES.into(),
        ],
        default_font: JETBRAINS_MONO,
        ..Default::default()
    })
    .run()
}

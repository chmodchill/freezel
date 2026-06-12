use iced::widget::{Stack, canvas, container, row, stack};
use iced::{Color, Font, Length, Subscription, time};
use iced_layershell::application;
use iced_layershell::reexport::Anchor;
use iced_layershell::settings::{LayerShellSettings, Settings};
use iced_layershell::to_layer_message;

use std::borrow::Cow;
use std::time::Duration;

mod panel;
mod widgets;

use panel::Panel;

pub const JETBRAINS_MONO: Font = Font::with_name("JetBrains Mono");

pub fn main() -> Result<(), iced_layershell::Error> {
    application(|| Shell, namespace, Shell::update, Shell::view)
        .style(Shell::style)
        .subscription(Shell::subscription)
        .settings(Settings {
            layer_settings: LayerShellSettings {
                size: Some((0, 40)),
                exclusive_zone: 40,
                anchor: Anchor::Top | Anchor::Left | Anchor::Right,
                ..Default::default()
            },
            antialiasing: true,
            fonts: vec![Cow::Borrowed(include_bytes!(
                "../fonts/JetBrainsMono-Regular.ttf"
            ))],
            default_font: JETBRAINS_MONO,
            ..Default::default()
        })
        .run()
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    ClockTick,
}

#[derive(Default)]
struct Shell;

impl Shell {
    fn update(&mut self, msg: Message) {
        if let Message::ClockTick = msg {}
    }

    fn view(&self) -> Stack<'_, Message> {
        let panel = canvas(Panel {}).width(Length::Fill).height(Length::Fill);

        let widgets = container(row![widgets::clock::clock()].spacing(10)).center(Length::Fill);

        stack!(panel, widgets)
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_mins(1)).map(|_| Message::ClockTick)
    }

    fn style(&self, theme: &iced::Theme) -> iced::theme::Style {
        use iced::theme::Style;
        Style {
            background_color: Color::TRANSPARENT,
            text_color: theme.palette().text,
        }
    }
}

fn namespace() -> String {
    String::from("freezel")
}

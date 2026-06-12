use chrono::Local;
use iced::Element;
use iced::widget::text;

use crate::app::Message;

pub fn clock<'a>() -> Element<'a, Message> {
    text(Local::now().format("%l:%M%p").to_string()).into()
}

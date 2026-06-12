use iced::theme::Style;
use iced::widget::{Stack, canvas, container, row, stack};
use iced::{Color, Length, Subscription, time};
use iced_layershell::to_layer_message;

use std::time::Duration;

use crate::panel::Panel;
use crate::widgets::clock::clock;
use crate::widgets::sys::SysInfo;

#[to_layer_message]
#[derive(Debug, Clone)]
pub enum Message {
    UpdateNet,
    UpdateRamCPU,
    UpdateCPUTemp,
}

pub struct App {
    sys: SysInfo,
}

impl App {
    pub fn new() -> Self {
        Self {
            sys: SysInfo::new(),
        }
    }

    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::UpdateNet => self.sys.update_net(),
            Message::UpdateRamCPU => self.sys.update_ram_cpu(None),
            Message::UpdateCPUTemp => self.sys.update_cpu_temp(),
            _ => {}
        }
    }

    pub fn view(&self) -> Stack<'_, Message> {
        let panel = canvas(Panel {}).width(Length::Fill).height(Length::Fill);

        //let widgets = container(row![clock(), self.sys.sysinfo()].spacing(10)).center(Length::Fill);
        let widgets = container(row![self.sys.sysinfo()]).center(Length::Fill);

        stack!(panel, widgets)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            time::every(Duration::from_secs(1)).map(|_| Message::UpdateNet),
            time::every(Duration::from_secs(2)).map(|_| Message::UpdateRamCPU),
            time::every(Duration::from_secs(5)).map(|_| Message::UpdateCPUTemp),
        ])
    }

    pub fn style(&self, theme: &iced::Theme) -> Style {
        Style {
            background_color: Color::TRANSPARENT,
            text_color: theme.palette().text,
        }
    }
}

use iced::border::Radius;
use iced::widget::{Container, container, row};
use iced::{Border, Theme, color, padding};
use lucide_icons::iced::{icon_cpu, icon_memory_stick, icon_thermometer};
use sysinfo::{Components, CpuRefreshKind, MemoryRefreshKind, Networks, RefreshKind, System};

use std::thread::sleep;

use crate::app::Message;

#[derive(Default)]
pub struct SysInfo {
    sys: System,
    networks: Networks,
    components: Components,
    ram: String,
    upload: String,
    download: String,
    cpu: String,
    cpu_temp: String,
}

impl SysInfo {
    pub fn new() -> Self {
        let mut sys = Self {
            sys: System::new_with_specifics(
                RefreshKind::nothing()
                    .with_cpu(CpuRefreshKind::nothing().with_cpu_usage())
                    .with_memory(MemoryRefreshKind::nothing().with_ram()),
            ),
            networks: Networks::new_with_refreshed_list(),
            components: Components::new_with_refreshed_list(),
            ..Default::default()
        };

        sys.update_net();
        sys.update_ram_cpu(Some(true));
        sys.update_cpu_temp();

        sys
    }

    pub fn update_net(&mut self) {
        self.networks.refresh(true);

        let active_interface = self.networks.iter().find(|(name, data)| {
            let is_hardware =
                name.starts_with("en") || name.starts_with("wl") || name.starts_with("eth");
            let has_traffic = data.transmitted() > 0 || data.received() > 0;

            is_hardware && has_traffic
        });

        if let Some((_, data)) = active_interface {
            self.upload = format!("{:.2}MB/s", data.transmitted() as f64 / 1_048_576.0);
            self.download = format!("{:.2}MB/s", data.received() as f64 / 1_048_576.0);
        }
    }

    pub fn update_ram_cpu(&mut self, wait: Option<bool>) {
        self.sys
            .refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        self.ram = format!(
            "{}%",
            (self.sys.used_memory() as f64 / self.sys.total_memory() as f64 * 100.0).round()
        );

        if let Some(true) = wait {
            sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL)
        }

        self.sys
            .refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
        self.cpu = format!("{}%", self.sys.global_cpu_usage().round());
    }

    pub fn update_cpu_temp(&mut self) {
        for comp in self.components.iter() {
            if comp.label().contains("Package id 0") {
                if let Some(temp) = comp.temperature() {
                    self.cpu_temp = format!("{}°C", temp);
                } else {
                    self.cpu_temp = "".to_string();
                }
                break;
            }
        }
    }

    pub fn sysinfo(&self) -> Container<'_, Message> {
        container(
            row![
                row![
                    row![icon_memory_stick(), &*self.ram].spacing(4),
                    row![icon_cpu(), &*self.cpu].spacing(4),
                ]
                .spacing(10),
                row![icon_thermometer(), &*self.cpu_temp].spacing(2)
            ]
            .spacing(8),
        )
        .style(|_theme: &Theme| {
            container::Style::default()
                .background(color!(0x271D1B))
                .border(Border {
                    color: color!(0xA08D87, 0.8),
                    width: 1.0,
                    radius: Radius::new(20),
                })
        })
        .padding(padding::vertical(2).horizontal(8))
    }
}

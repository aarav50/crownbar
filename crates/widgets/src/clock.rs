//! Clock widget and the calendar panel behind it.
//!
//! The pill is the date and time. The panel is the same reading written large,
//! over a month grid that can be paged — which is the one thing the pill
//! cannot say and the reason to click it. The grid pages itself, and starts
//! over on today's month each time the panel opens.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use chrono::{Datelike, Local};
use crownbar_config::BarSettings;
use crownos_config::Subscription;
use crownui::kit::CalendarDate;

use crate::{
    AfterAction, BarWidget, PopupAction, PopupSpec,
    popup::{PanelBuilder, Row},
};
use crownbar_integrations::{
    Services,
    link::{self, SettingsPane},
};

pub struct ClockWidget {
    label: String,
    targets: Vec<Option<Target>>,
    /// `bar.clock_24_hour`, followed live.
    hours_24: Arc<AtomicBool>,
    _follow: Option<Subscription>,
}

#[derive(Clone, Copy)]
enum Target {
    Settings,
}

impl ClockWidget {
    pub fn new() -> Self {
        let settings: BarSettings = crownos_config::load(BarSettings::SECTION);
        let hours_24 = Arc::new(AtomicBool::new(settings.clock_24_hour));
        let followed = Arc::clone(&hours_24);
        let follow = crownos_config::subscribe_typed(BarSettings::SECTION, move |edited: BarSettings| {
            followed.store(edited.clock_24_hour, Ordering::Relaxed);
        });
        let mut widget = Self {
            label: String::new(),
            targets: Vec::new(),
            hours_24,
            _follow: Some(follow),
        };
        widget.refresh();
        widget
    }

    /// `15:42` or `3:42 PM`, as the setting says.
    fn time_format(&self) -> &'static str {
        if self.hours_24.load(Ordering::Relaxed) {
            "%H:%M"
        } else {
            "%-I:%M %p"
        }
    }

    fn refresh(&mut self) -> bool {
        let label = Local::now()
            .format(&format!("%a %e %b {}", self.time_format()))
            .to_string();
        let changed = label != self.label;
        self.label = label;
        changed
    }
}

impl Default for ClockWidget {
    fn default() -> Self {
        Self::new()
    }
}

impl BarWidget for ClockWidget {
    fn id(&self) -> &str {
        "clock"
    }

    fn update(&mut self) -> bool {
        self.refresh()
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn popup(&mut self, _services: &Services) -> Option<PopupSpec> {
        let now = Local::now();
        let mut panel = PanelBuilder::new();
        panel.row(Row::Readout {
            primary: now.format(self.time_format()).to_string(),
            secondary: now.format("%A, %e %B %Y").to_string(),
        });
        panel.row(Row::Separator);
        let today = now.date_naive();
        panel.row(Row::Calendar(CalendarDate::new(
            today.year(),
            today.month() as u8,
            today.day() as u8,
        )));
        panel.row(Row::Separator);
        panel.action(Row::action("Date & Time Settings…"), Target::Settings);

        let (spec, targets) = panel.finish();
        self.targets = targets;
        Some(spec)
    }

    fn on_popup(&mut self, action: PopupAction, _services: &Services) -> AfterAction {
        let PopupAction::Activate { row } = action else {
            return AfterAction::Stay;
        };
        match self.targets.get(row).copied().flatten() {
            Some(Target::Settings) => link::open(SettingsPane::DateTime),
            None => return AfterAction::Stay,
        }
        AfterAction::Close
    }

    /// The panel restates itself every second so the readout is the time and
    /// not the time it opened at.
    fn popup_poll(&mut self, slow: bool) -> bool {
        slow
    }
}

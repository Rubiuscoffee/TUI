use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;

use ratatui::style::Color;

#[derive(PartialEq)]
pub enum CurrentScreen {
    Welcome,
    Main,
    Editing,
    Searching,
    Settings,
    Help,
    Exiting,
}#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Theme {
    LipGloss,
    Ocean,
    Retro,
    Blush,
    Cyberpunk,
    Monokai,
    Vercel,
}

fn default_rows() -> usize { 5 }
fn default_cols() -> usize { 7 }

#[derive(Serialize, Deserialize, Clone)]
pub struct AppState {
    pub stations: Vec<Option<String>>,
    pub logs: Vec<String>,
    #[serde(default = "default_theme")]
    pub theme: Theme,
    #[serde(default = "default_rows")]
    pub rows: usize,
    #[serde(default = "default_cols")]
    pub cols: usize,
}

fn default_theme() -> Theme {
    Theme::LipGloss
}

pub struct ThemeColors {
    pub bg: Color,
    pub text: Color,
    pub primary: Color,
    pub secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub muted: Color,
}

pub struct App {
    pub current_screen: CurrentScreen,
    pub state: AppState,
    pub selected_index: usize,
    pub input_buffer: String,
    pub error_msg: Option<String>,
    pub search_query: String,
    pub search_results: Vec<usize>,
    pub settings_tab: usize,
    pub settings_active_tab: bool,
    pub settings_theme_index: usize,
    pub settings_action_index: usize,
    pub settings_grid_field: usize,
    pub theme_confirmation: bool,
    pub action_confirmation: bool,
    pub grid_confirmation: bool,
    pub pending_rows: usize,
    pub pending_cols: usize,
    pub moving_station_index: Option<usize>,
    pub swap_confirmation: Option<usize>,
}

impl App {
    pub fn new() -> App {
        let default_state = AppState {
            rows: 5,
            cols: 7,
            stations: vec![None; 35],
            logs: Vec::new(),
            theme: Theme::LipGloss,
        };

        let mut state = if let Ok(data) = fs::read_to_string("datos.json") {
            if let Ok(loaded_state) = serde_json::from_str(&data) {
                loaded_state
            } else {
                default_state
            }
        } else {
            default_state
        };

        let required_len = state.rows * state.cols;
        if state.stations.len() < required_len {
            state.stations.resize(required_len, None);
        }

        let pending_rows = state.rows;
        let pending_cols = state.cols;

        App {
            current_screen: CurrentScreen::Welcome,
            state,
            selected_index: 0,
            input_buffer: String::new(),
            error_msg: None,
            search_query: String::new(),
            search_results: Vec::new(),
            settings_tab: 0,
            settings_active_tab: false,
            settings_theme_index: 0,
            settings_action_index: 0,
            settings_grid_field: 0,
            theme_confirmation: false,
            action_confirmation: false,
            grid_confirmation: false,
            pending_rows,
            pending_cols,
            moving_station_index: None,
            swap_confirmation: None,
        }
    }

    pub fn save_state(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.state) {
            let _ = fs::write("datos.json", json);
        }
    }

    pub fn add_log(&mut self, message: String) {
        let time = Local::now().format("%H:%M:%S").to_string();
        self.state.logs.push(format!("{} - {}", time, message));
        if self.state.logs.len() > 10 {
            self.state.logs.remove(0);
        }
    }

    pub fn update_search(&mut self) {
        self.search_results.clear();
        if self.search_query.trim().is_empty() {
            return;
        }
        let query = self.search_query.to_lowercase();
        for (i, station) in self.state.stations.iter().enumerate() {
            if let Some(name) = station {
                if name.to_lowercase().contains(&query) {
                    self.search_results.push(i);
                }
            }
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index >= self.state.cols {
            self.selected_index -= self.state.cols;
        }
        self.error_msg = None;
    }

    pub fn move_down(&mut self) {
        let capacity = self.state.rows * self.state.cols;
        if self.selected_index + self.state.cols < capacity {
            self.selected_index += self.state.cols;
        }
        self.error_msg = None;
    }

    pub fn move_left(&mut self) {
        if self.selected_index % self.state.cols > 0 {
            self.selected_index -= 1;
        }
        self.error_msg = None;
    }

    pub fn move_right(&mut self) {
        let capacity = self.state.rows * self.state.cols;
        if self.selected_index % self.state.cols < (self.state.cols - 1) && self.selected_index < (capacity - 1) {
            self.selected_index += 1;
        }
        self.error_msg = None;
    }

    pub fn handle_enter(&mut self) {
        self.error_msg = None;
        if self.state.stations[self.selected_index].is_none() {
            self.current_screen = CurrentScreen::Editing;
            self.input_buffer.clear();
        }
    }
    
    pub fn release_station(&mut self) {
        if let Some(name) = &self.state.stations[self.selected_index].clone() {
            self.state.stations[self.selected_index] = None;
            self.add_log(format!("Puesto {} liberado (era {})", self.selected_index + 1, name));
            self.error_msg = Some("Puesto liberado.".to_string());
            self.save_state();
            self.update_search();
        }
    }

    pub fn theme_colors(&self) -> ThemeColors {
        if self.current_screen == CurrentScreen::Settings && self.settings_tab == 0 {
            let preview_theme = match self.settings_theme_index {
                0 => Theme::LipGloss,
                1 => Theme::Ocean,
                2 => Theme::Retro,
                3 => Theme::Blush,
                4 => Theme::Cyberpunk,
                5 => Theme::Monokai,
                6 => Theme::Vercel,
                _ => self.state.theme.clone(),
            };
            return Self::get_theme_colors(&preview_theme);
        }

        Self::get_theme_colors(&self.state.theme)
    }

    pub fn get_theme_colors(theme: &Theme) -> ThemeColors {
        match theme {
            Theme::LipGloss => ThemeColors {
                bg: Color::Rgb(30, 30, 36),
                text: Color::Rgb(210, 210, 210),
                primary: Color::Rgb(255, 110, 199),
                secondary: Color::Rgb(157, 101, 255),
                success: Color::Rgb(166, 227, 161),
                warning: Color::Rgb(243, 139, 168),
                muted: Color::Rgb(88, 88, 88),
            },
            Theme::Ocean => ThemeColors {
                bg: Color::Rgb(20, 35, 50),
                text: Color::Rgb(220, 230, 240),
                primary: Color::Rgb(0, 180, 216),
                secondary: Color::Rgb(0, 119, 182),
                success: Color::Rgb(144, 224, 239),
                warning: Color::Rgb(214, 40, 40),
                muted: Color::Rgb(108, 117, 125),
            },
            Theme::Retro => ThemeColors {
                bg: Color::Rgb(40, 40, 40),
                text: Color::Rgb(250, 240, 230),
                primary: Color::Rgb(244, 162, 97),
                secondary: Color::Rgb(233, 196, 106),
                success: Color::Rgb(42, 157, 143),
                warning: Color::Rgb(231, 111, 81),
                muted: Color::Rgb(150, 140, 130),
            },
            Theme::Blush => ThemeColors {
                bg: Color::Rgb(35, 20, 25),
                text: Color::Rgb(240, 210, 220),
                primary: Color::Rgb(244, 143, 177),
                secondary: Color::Rgb(186, 104, 200),
                success: Color::Rgb(129, 199, 132),
                warning: Color::Rgb(229, 115, 115),
                muted: Color::Rgb(150, 130, 140),
            },
            Theme::Cyberpunk => ThemeColors {
                bg: Color::Rgb(15, 15, 30),
                text: Color::Rgb(0, 255, 255),
                primary: Color::Rgb(255, 0, 85),
                secondary: Color::Rgb(255, 255, 0),
                success: Color::Rgb(0, 255, 153),
                warning: Color::Rgb(255, 60, 0),
                muted: Color::Rgb(90, 90, 120),
            },
            Theme::Monokai => ThemeColors {
                bg: Color::Rgb(39, 40, 34),
                text: Color::Rgb(248, 248, 242),
                primary: Color::Rgb(249, 38, 114),
                secondary: Color::Rgb(102, 217, 239),
                success: Color::Rgb(166, 226, 46),
                warning: Color::Rgb(253, 151, 31),
                muted: Color::Rgb(117, 113, 94),
            },
            Theme::Vercel => ThemeColors {
                bg: Color::Rgb(0, 0, 0),
                text: Color::Rgb(237, 237, 237),
                primary: Color::Rgb(255, 255, 255),
                secondary: Color::Rgb(136, 136, 136),
                success: Color::Rgb(0, 112, 243),
                warning: Color::Rgb(255, 0, 0),
                muted: Color::Rgb(51, 51, 51),
            },
        }
    }
}

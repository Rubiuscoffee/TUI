use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{error::Error, io};

pub mod app;
pub mod ui;

use crate::{
    app::{App, CurrentScreen},
    ui::ui,
};

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()>
where
    std::io::Error: From<<B as Backend>::Error>,
{
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Release {
                continue;
            }

            match app.current_screen {
                CurrentScreen::Welcome => {
                    app.current_screen = CurrentScreen::Main;
                }
                CurrentScreen::Main => {
                    if let Some(target) = app.swap_confirmation {
                        match key.code {
                            KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Enter => {
                                if let Some(origin) = app.moving_station_index {
                                    app.state.stations.swap(origin, target);
                                    let origin_name = app.state.stations[target].clone().unwrap_or_default();
                                    let target_name = app.state.stations[origin].clone();
                                    
                                    if let Some(tn) = target_name {
                                        app.add_log(format!("Se intercambió a {} por {}", origin_name, tn));
                                        app.error_msg = Some("Intercambio exitoso".to_string());
                                    } else {
                                        app.add_log(format!("{} fue movido al Puesto {}", origin_name, target + 1));
                                        app.error_msg = Some("Movimiento exitoso".to_string());
                                    }
                                    app.save_state();
                                }
                                app.moving_station_index = None;
                                app.swap_confirmation = None;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                app.swap_confirmation = None;
                                app.moving_station_index = None;
                                app.error_msg = Some("Acción cancelada".to_string());
                            }
                            _ => {}
                        }
                        continue;
                    }

                    match key.code {
                        KeyCode::Char('q') => {
                            app.current_screen = CurrentScreen::Exiting;
                            app.save_state();
                            return Ok(());
                        }
                        KeyCode::Esc => {
                            if app.moving_station_index.is_some() {
                                app.moving_station_index = None;
                                app.error_msg = Some("Movimiento cancelado".to_string());
                            } else {
                                app.current_screen = CurrentScreen::Exiting;
                                app.save_state();
                                return Ok(());
                            }
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            app.current_screen = CurrentScreen::Settings;
                            app.settings_tab = 0;
                            app.settings_active_tab = false;
                            app.settings_theme_index = app.state.theme.clone() as usize;
                            app.pending_rows = app.state.rows;
                            app.pending_cols = app.state.cols;
                            app.error_msg = None;
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') => {
                            if app.moving_station_index.is_some() {
                                app.moving_station_index = None;
                                app.error_msg = Some("Movimiento cancelado".to_string());
                            } else {
                                if app.state.stations[app.selected_index].is_some() {
                                    app.moving_station_index = Some(app.selected_index);
                                    app.error_msg = Some("Moviendo... navega y presiona Enter para soltar".to_string());
                                } else {
                                    app.error_msg = Some("No hay nadie en este puesto para mover".to_string());
                                }
                            }
                        }
                        KeyCode::Up => app.move_up(),
                        KeyCode::Down => app.move_down(),
                        KeyCode::Left => app.move_left(),
                        KeyCode::Right => app.move_right(),
                        KeyCode::Enter => {
                            if let Some(origin) = app.moving_station_index {
                                if origin == app.selected_index {
                                    app.moving_station_index = None;
                                    app.error_msg = Some("Movimiento cancelado".to_string());
                                } else {
                                    app.swap_confirmation = Some(app.selected_index);
                                }
                            } else {
                                app.handle_enter()
                            }
                        }
                        KeyCode::Delete | KeyCode::Backspace => app.release_station(),
                        KeyCode::Char('/') | KeyCode::Char('f') | KeyCode::Char('F') => {
                            app.current_screen = CurrentScreen::Searching;
                            app.search_query.clear();
                            app.search_results.clear();
                            app.error_msg = None;
                        }
                        KeyCode::Char('h') | KeyCode::Char('H') => {
                            app.current_screen = CurrentScreen::Help;
                            app.error_msg = None;
                        }
                        _ => {}
                    }
                },
                CurrentScreen::Editing => match key.code {
                    KeyCode::Enter => {
                        let name = app.input_buffer.trim().to_string();
                        if name.is_empty() {
                            app.error_msg = Some("El nombre no puede estar vacío".to_string());
                        } else {
                            app.state.stations[app.selected_index] = Some(name.clone());
                            app.add_log(format!("Puesto {} asignado a {}", app.selected_index + 1, name));
                            app.save_state();
                            app.current_screen = CurrentScreen::Main;
                            app.input_buffer.clear();
                            app.error_msg = None;
                        }
                    }
                    KeyCode::Esc => {
                        app.current_screen = CurrentScreen::Main;
                        app.input_buffer.clear();
                        app.error_msg = None;
                    }
                    KeyCode::Backspace => {
                        app.input_buffer.pop();
                    }
                    KeyCode::Char(c) => {
                        app.input_buffer.push(c);
                    }
                    _ => {}
                },
                CurrentScreen::Searching => match key.code {
                    KeyCode::Esc | KeyCode::Enter => {
                        app.current_screen = CurrentScreen::Main;
                        app.search_query.clear();
                        app.search_results.clear();
                    }
                    KeyCode::Backspace => {
                        app.search_query.pop();
                        app.update_search();
                    }
                    KeyCode::Char(c) => {
                        app.search_query.push(c);
                        app.update_search();
                    }
                    _ => {}
                },
                CurrentScreen::Settings => {
                    if app.theme_confirmation {
                        match key.code {
                            KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Enter => {
                                use crate::app::Theme;
                                app.state.theme = match app.settings_theme_index {
                                    0 => Theme::LipGloss,
                                    1 => Theme::Ocean,
                                    2 => Theme::Retro,
                                    3 => Theme::Blush,
                                    4 => Theme::Cyberpunk,
                                    5 => Theme::Monokai,
                                    6 => Theme::Vercel,
                                    _ => Theme::LipGloss,
                                };
                                app.save_state();
                                app.error_msg = Some("Tema visual guardado con éxito".to_string());
                                app.theme_confirmation = false;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                app.theme_confirmation = false;
                                app.error_msg = Some("Cambio de tema cancelado".to_string());
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if app.action_confirmation {
                        match key.code {
                            KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Enter => {
                                match app.settings_action_index {
                                    0 => {
                                        for s in &mut app.state.stations {
                                            *s = None;
                                        }
                                        app.add_log("Se liberaron todos los puestos".to_string());
                                    }
                                    1 => {
                                        use rand::seq::IndexedRandom;
                                        let names = vec!["Juan", "Maria", "Pedro", "Ana", "Carlos", "Sofia", "Luisa", "Diego", "Valeria", "Mateo", "Andres", "Camila", "Alejandro", "Paula", "Daniel"];
                                        let mut rng = rand::rng();
                                        let mut assigned = 0;
                                        for s in &mut app.state.stations {
                                            if s.is_none() {
                                                *s = Some(names.choose(&mut rng).unwrap().to_string());
                                                assigned += 1;
                                            }
                                        }
                                        app.add_log(format!("Se asignaron {} puestos aleatoriamente", assigned));
                                    }
                                    2 => {
                                        use rand::seq::IndexedRandom;
                                        let names = vec!["Juan", "Maria", "Pedro", "Ana", "Carlos", "Sofia", "Luisa", "Diego", "Valeria", "Mateo", "Andres", "Camila", "Alejandro", "Paula", "Daniel"];
                                        let mut rng = rand::rng();
                                        for s in &mut app.state.stations {
                                            *s = Some(names.choose(&mut rng).unwrap().to_string());
                                        }
                                        app.add_log("Se reasignaron todos los puestos aleatoriamente".to_string());
                                    }
                                    3 => {
                                        app.state.logs.clear();
                                        app.add_log("Historial de registro borrado".to_string());
                                    }
                                    4 | 5 | 6 => {
                                        app.add_log("Cambio de idioma está en desarrollo (Beta)".to_string());
                                    }
                                    _ => {}
                                }
                                app.save_state();
                                app.error_msg = Some("Acción ejecutada con éxito".to_string());
                                app.action_confirmation = false;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                app.action_confirmation = false;
                                app.error_msg = Some("Acción cancelada".to_string());
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if app.grid_confirmation {
                        match key.code {
                            KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Enter => {
                                app.state.rows = app.pending_rows;
                                app.state.cols = app.pending_cols;
                                app.state.stations.resize(app.state.rows * app.state.cols, None);
                                app.save_state();
                                app.error_msg = Some("Dimensiones de cuadrícula aplicadas".to_string());
                                app.grid_confirmation = false;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                app.pending_rows = app.state.rows;
                                app.pending_cols = app.state.cols;
                                app.grid_confirmation = false;
                                app.error_msg = Some("Edición de cuadrícula cancelada".to_string());
                            }
                            _ => {}
                        }
                        continue;
                    }

                    match key.code {
                        KeyCode::Esc => {
                            if app.settings_active_tab {
                                app.settings_active_tab = false;
                            } else {
                                app.current_screen = CurrentScreen::Main;
                            }
                        }
                        KeyCode::Left => {
                            if app.settings_active_tab {
                                if app.settings_tab == 1 && app.settings_grid_field > 0 {
                                    if app.settings_grid_field == 1 && app.pending_rows > 1 {
                                        let capacity = (app.pending_rows - 1) * app.pending_cols;
                                        let is_safe = app.state.stations.iter().rposition(|s| s.is_some()).map_or(true, |idx| idx < capacity);
                                        if is_safe {
                                            app.pending_rows -= 1;
                                        } else {
                                            app.error_msg = Some("No se puede reducir la cuadrícula. Hay puestos ocupados fuera del nuevo límite.".to_string());
                                        }
                                    } else if app.settings_grid_field == 2 && app.pending_cols > 1 {
                                        let capacity = app.pending_rows * (app.pending_cols - 1);
                                        let is_safe = app.state.stations.iter().rposition(|s| s.is_some()).map_or(true, |idx| idx < capacity);
                                        if is_safe {
                                            app.pending_cols -= 1;
                                        } else {
                                            app.error_msg = Some("No se puede reducir la cuadrícula. Hay puestos ocupados fuera del nuevo límite.".to_string());
                                        }
                                    }
                                } else {
                                    app.settings_active_tab = false;
                                }
                            }
                        }
                        KeyCode::Right => {
                            if !app.settings_active_tab {
                                app.settings_active_tab = true;
                            } else if app.settings_tab == 1 && app.settings_grid_field > 0 {
                                if app.settings_grid_field == 1 && app.pending_rows < 20 {
                                    app.pending_rows += 1;
                                } else if app.settings_grid_field == 2 && app.pending_cols < 20 {
                                    app.pending_cols += 1;
                                }
                            }
                        }
                        KeyCode::Up => {
                            if !app.settings_active_tab {
                                if app.settings_tab > 0 {
                                    app.settings_tab -= 1;
                                    app.settings_theme_index = app.state.theme.clone() as usize;
                                    app.settings_grid_field = 0;
                                }
                            } else {
                                if app.settings_tab == 0 {
                                    if app.settings_action_index > 0 {
                                        app.settings_action_index -= 1;
                                    }
                                } else if app.settings_tab == 1 {
                                    if app.settings_grid_field > 0 {
                                        app.settings_grid_field -= 1;
                                    } else if app.settings_theme_index > 0 {
                                        app.settings_theme_index -= 1;
                                    }
                                }
                            }
                        }
                        KeyCode::Down => {
                            if !app.settings_active_tab {
                                if app.settings_tab < 2 {
                                    app.settings_tab += 1;
                                    app.settings_theme_index = app.state.theme.clone() as usize;
                                    app.settings_grid_field = 0;
                                }
                            } else {
                                if app.settings_tab == 0 {
                                    if app.settings_action_index < 6 { 
                                        app.settings_action_index += 1;
                                    }
                                } else if app.settings_tab == 1 {
                                    if app.settings_grid_field == 0 && app.settings_theme_index < 6 {
                                        app.settings_theme_index += 1;
                                    } else if app.settings_grid_field == 0 && app.settings_theme_index == 6 {
                                        app.settings_grid_field = 1;
                                    } else if app.settings_grid_field == 1 {
                                        app.settings_grid_field = 2;
                                    }
                                }
                            }
                        }
                        KeyCode::Enter => {
                            if !app.settings_active_tab {
                                app.settings_active_tab = true;
                            } else {
                                if app.settings_tab == 0 {
                                    app.action_confirmation = true;
                                } else if app.settings_tab == 1 {
                                    if app.settings_grid_field == 0 {
                                        app.theme_confirmation = true;
                                    } else {
                                        app.grid_confirmation = true;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                },
                CurrentScreen::Help => match key.code {
                    KeyCode::Esc | KeyCode::Char('h') | KeyCode::Char('H') => {
                        app.current_screen = CurrentScreen::Main;
                    }
                    _ => {}
                },
                CurrentScreen::Exiting => return Ok(()),
            }
        }
    }
}

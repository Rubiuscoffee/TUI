use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap, List, ListItem},
    Frame,
};

use crate::app::{App, CurrentScreen};

pub fn ui(f: &mut Frame, app: &App) {
    let c = app.theme_colors();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(f.area());

    let title = Paragraph::new(vec![Line::from(vec![Span::styled(
        " ✦ Gestor de Puestos ✦ ",
        Style::default().fg(c.bg).bg(c.primary).add_modifier(Modifier::BOLD),
    )])])
    .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(c.primary)).border_type(BorderType::Rounded))
    .alignment(Alignment::Center);
    f.render_widget(title, chunks[0]);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(chunks[1]);

    let mut grid_constraints_y: Vec<Constraint> = Vec::new();
    for _ in 0..app.state.rows {
        grid_constraints_y.push(Constraint::Ratio(1, app.state.rows as u32));
    }

    let grid_chunks_y = Layout::default()
        .direction(Direction::Vertical)
        .constraints(grid_constraints_y)
        .split(main_chunks[0]);

    for row in 0..app.state.rows {
        let mut grid_constraints_x: Vec<Constraint> = Vec::new();
        for _ in 0..app.state.cols {
            grid_constraints_x.push(Constraint::Ratio(1, app.state.cols as u32));
        }

        let grid_chunks_x = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(grid_constraints_x)
            .split(grid_chunks_y[row]);

        for col in 0..app.state.cols {
            let index = row * app.state.cols + col;
            let capacity = app.state.rows * app.state.cols;
            if index >= capacity {
                break;
            }

            let station_state = &app.state.stations[index];

            let mut border_style = Style::default().fg(c.muted);
            let mut block_type = BorderType::Plain;
            
            if app.current_screen == CurrentScreen::Searching && app.search_results.contains(&index) {
                border_style = border_style.fg(c.primary).add_modifier(Modifier::BOLD);
                block_type = BorderType::Thick;
            } else if app.selected_index == index {
                border_style = border_style.fg(c.secondary).add_modifier(Modifier::BOLD);
                block_type = BorderType::Thick;
            }

            if Some(index) == app.moving_station_index {
                border_style = border_style.fg(c.primary).add_modifier(Modifier::BOLD).add_modifier(Modifier::SLOW_BLINK);
                block_type = BorderType::Double;
            }

            let (text, content_style) = if let Some(owner) = station_state {
                (format!("{}\nOcupado", owner), Style::default().fg(c.warning))
            } else {
                ("Libre".to_string(), Style::default().fg(c.success))
            };

            let block = Block::default()
                .title(format!(" P{} ", index + 1))
                .borders(Borders::ALL)
                .border_type(block_type)
                .border_style(border_style);

            let p = Paragraph::new(text)
                .style(content_style)
                .block(block)
                .alignment(Alignment::Center);
            f.render_widget(p, grid_chunks_x[col]);
        }
    }

    let sidebar_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(6),
            Constraint::Min(0),
        ])
        .split(main_chunks[1]);

    let total = app.state.rows * app.state.cols;
    let occupied = app.state.stations.iter().filter(|s| s.is_some()).count();
    let free = total - occupied;

    let stats_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(1), Constraint::Length(1)])
        .split(sidebar_chunks[0].inner(ratatui::layout::Margin { vertical: 1, horizontal: 1 }));

    let stats_text = vec![
        Line::from(vec![Span::styled(format!("Total de puestos: {}", total), Style::default().fg(c.text))]),
    ];
    let stats_p = Paragraph::new(stats_text);
    
    f.render_widget(Block::default().title(" Estadísticas ").borders(Borders::ALL).border_style(Style::default().fg(c.primary)).border_type(BorderType::Rounded), sidebar_chunks[0]);
    f.render_widget(stats_p, stats_layout[0]);
    
    let free_percent = if total > 0 { (free as f64 / total as f64) * 100.0 } else { 0.0 };
    let occupied_percent = if total > 0 { (occupied as f64 / total as f64) * 100.0 } else { 0.0 };

    let free_gauge = ratatui::widgets::LineGauge::default()
        .filled_style(Style::default().fg(c.success))
        .unfilled_style(Style::default().fg(c.muted))
        .filled_symbol(ratatui::symbols::line::THICK_HORIZONTAL)
        .unfilled_symbol(ratatui::symbols::line::HORIZONTAL)
        .ratio(if total > 0 { free as f64 / total as f64 } else { 0.0 })
        .label(format!(" Libres: {:.1}% ", free_percent));
    f.render_widget(free_gauge, stats_layout[1]);

    let occupied_gauge = ratatui::widgets::LineGauge::default()
        .filled_style(Style::default().fg(c.warning))
        .unfilled_style(Style::default().fg(c.muted))
        .filled_symbol(ratatui::symbols::line::THICK_HORIZONTAL)
        .unfilled_symbol(ratatui::symbols::line::HORIZONTAL)
        .ratio(if total > 0 { occupied as f64 / total as f64 } else { 0.0 })
        .label(format!(" Ocupados: {:.1}% ", occupied_percent));
    f.render_widget(occupied_gauge, stats_layout[2]);

    let (status, owner, status_color) = if let Some(o) = &app.state.stations[app.selected_index] {
        ("Ocupado", o.clone(), c.warning)
    } else {
        ("Libre", "-".to_string(), c.success)
    };
    
    let details_text = vec![
        Line::from(vec![Span::styled(format!(" Puesto: P{}", app.selected_index + 1), Style::default().fg(c.text))]),
        Line::from(vec![
            Span::styled(" Estado: ", Style::default().fg(c.text)),
            Span::styled(status, Style::default().fg(status_color).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![Span::styled(format!(" Asignado a: {}", owner), Style::default().fg(c.text))]),
    ];
    let details_p = Paragraph::new(details_text)
        .block(Block::default().title(" Detalles en Vivo ").borders(Borders::ALL).border_style(Style::default().fg(c.secondary)).border_type(BorderType::Rounded));
    f.render_widget(details_p, sidebar_chunks[1]);

    let mut logs_text = vec![];
    for log in app.state.logs.iter().rev() {
        logs_text.push(Line::from(Span::styled(format!(" ~ {}", log), Style::default().fg(c.text))));
    }
    let logs_p = Paragraph::new(logs_text)
        .block(Block::default().title(" Registro Reciente ").borders(Borders::ALL).border_style(Style::default().fg(c.muted)).border_type(BorderType::Rounded));
    f.render_widget(logs_p, sidebar_chunks[2]);


    let footer_text = match app.current_screen {
        CurrentScreen::Main => {
            if app.moving_station_index.is_some() {
                " Esc/m: Cancelar Mover • Enter: Soltar/Intercambiar "
            } else {
                " c: Conf • h: Ayuda • q/Esc: Salir • m: Mover • Enter: Asignar • Del: Liberar • /: Buscar "
            }
        },
        CurrentScreen::Editing => " Esc: Cancelar • Enter: Confirmar ",
        CurrentScreen::Searching => " Esc/Enter: Terminar búsqueda ",
        CurrentScreen::Settings => " ↑/↓: Navegar • ←/→: Paneles • Enter: Aplicar • Esc: Salir de Conf. ",
        _ => "",
    };
    
    let mut footer_spans = vec![Span::styled(footer_text, Style::default().fg(c.bg).bg(c.secondary).add_modifier(Modifier::BOLD))];
    if let Some(msg) = &app.error_msg {
        footer_spans.push(Span::styled(format!(" ⚠ {} ", msg), Style::default().fg(c.bg).bg(c.warning).add_modifier(Modifier::BOLD)));
    }

    let footer = Paragraph::new(Line::from(footer_spans))
        .block(Block::default().borders(Borders::NONE))
        .alignment(Alignment::Center);
    
    let footer_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(c.muted));
    let footer_inner = footer_block.inner(chunks[2]);
    f.render_widget(footer_block, chunks[2]);
    f.render_widget(footer, footer_inner);


    match app.current_screen {
        CurrentScreen::Main => {
            if let Some(target_idx) = app.swap_confirmation {
                if let Some(origin_idx) = app.moving_station_index {
                    let origin_name = app.state.stations[origin_idx].clone().unwrap_or_default();
                    let target_opt = app.state.stations[target_idx].clone();
                    let popup_area = centered_rect(50, 20, f.area());
                    f.render_widget(Clear, popup_area);

                    let title = if target_opt.is_some() { " Confirmar Intercambio " } else { " Confirmar Movimiento " };
                    
                    let block = Block::default()
                        .title(title)
                        .borders(Borders::ALL)
                        .border_type(BorderType::Thick)
                        .border_style(Style::default().fg(c.warning));

                    let question_text = if let Some(target_name) = target_opt {
                        format!("¿Intercambiar a {} por {}?", origin_name, target_name)
                    } else {
                        format!("¿Mover a {} al Puesto {}?", origin_name, target_idx + 1)
                    };

                    let confirm_text = vec![
                        Line::from(""),
                        Line::from(Span::styled(question_text, Style::default().fg(c.text))),
                        Line::from(""),
                        Line::from(""),
                        Line::from(vec![
                            Span::styled(" [S]í / Enter ", Style::default().bg(c.success).fg(c.bg).add_modifier(Modifier::BOLD)),
                            Span::raw("     "),
                            Span::styled(" [N]o / Esc ", Style::default().bg(c.warning).fg(c.bg).add_modifier(Modifier::BOLD)),
                        ]),
                    ];
                    let p = Paragraph::new(confirm_text)
                        .block(block)
                        .alignment(Alignment::Center);
                    f.render_widget(p, popup_area);
                }
            }
        },
        CurrentScreen::Editing => {
            let popup_area = centered_rect(50, 20, f.area());
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(" Asignar Persona al Puesto ")
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(c.primary));

            let p = Paragraph::new(format!("Nombre: {}█", app.input_buffer))
                .style(Style::default().fg(c.text))
                .block(block)
                .wrap(Wrap { trim: true });
            f.render_widget(p, popup_area);
        },
        CurrentScreen::Searching => {
            let popup_area = centered_rect(50, 20, f.area());
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(" Buscar Persona ")
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(c.primary));
            let p = Paragraph::new(format!("Nombre: {}█", app.search_query))
                .style(Style::default().fg(c.text))
                .block(block)
                .wrap(Wrap { trim: true });
            f.render_widget(p, popup_area);
        },
        CurrentScreen::Settings => {
            let popup_area = centered_rect(80, 70, f.area());
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(" Configuración ")
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(c.secondary));
            
            let inner_area = block.inner(popup_area);
            f.render_widget(block, popup_area);

            let settings_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(25), Constraint::Percentage(75)])
                .split(inner_area);

            let tabs = vec!["General", "Estilo", "Acerca de"];
            let mut tabs_text = vec![Line::from("")];
            for (i, tab) in tabs.iter().enumerate() {
                let mut style = Style::default().fg(c.text);
                if i == app.settings_tab {
                    style = style.fg(c.primary).add_modifier(Modifier::BOLD);
                    if !app.settings_active_tab {
                        style = style.bg(c.muted);
                    }
                }
                tabs_text.push(Line::from(Span::styled(format!(" {} ", tab), style)));
                tabs_text.push(Line::from(""));
            }
            let tabs_block = Block::default().borders(Borders::RIGHT).border_style(Style::default().fg(c.muted));
            let p_tabs = Paragraph::new(tabs_text).block(tabs_block);
            f.render_widget(p_tabs, settings_chunks[0]);

            match app.settings_tab {
                0 => {
                    let actions = vec![
                        "Limpiar todos los puestos", 
                        "Asignar puestos vacíos aleatoriamente", 
                        "Asignar todos los puestos aleatoriamente", 
                        "Borrar historial de logs"
                    ];
                    let mut content_text = vec![
                        Line::from(""),
                        Line::from(Span::styled(" Acciones de salón:", Style::default().fg(c.muted))),
                        Line::from(""),
                    ];
                    
                    for (i, a) in actions.iter().enumerate() {
                        let mut style = Style::default().fg(c.text);
                        if i == app.settings_action_index {
                            style = style.fg(c.primary).add_modifier(Modifier::BOLD);
                            if app.settings_active_tab {
                                style = style.bg(c.muted);
                            }
                        }
                        
                        let prefix = if i == app.settings_action_index { ">" } else { " " };
                        content_text.push(Line::from(Span::styled(format!(" {} {} ", prefix, a), style)));
                    }

                    content_text.push(Line::from(""));
                    content_text.push(Line::from(vec![
                        Span::styled(" Idioma ", Style::default().fg(c.muted)),
                        Span::styled("(Beta):", Style::default().fg(c.warning).add_modifier(Modifier::BOLD)),
                    ]));
                    content_text.push(Line::from(""));

                    let lang_options = vec!["Español", "Inglés", "Francés"];
                    for (i, l) in lang_options.iter().enumerate() {
                        let actual_i = i + 4;
                        let mut style = Style::default().fg(c.text);
                        if actual_i == app.settings_action_index {
                            style = style.fg(c.primary).add_modifier(Modifier::BOLD);
                            if app.settings_active_tab {
                                style = style.bg(c.muted);
                            }
                        }
                        
                        let prefix = if actual_i == app.settings_action_index { ">" } else { " " };
                        let suffix = if i == 0 { " [A]" } else { "" };
                        
                        content_text.push(Line::from(Span::styled(format!(" {} {}{}", prefix, l, suffix), style)));
                        
                        if i == 0 {
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled("          ", Style::default().bg(ratatui::style::Color::Rgb(170, 21, 27)))]));
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled("          ", Style::default().bg(ratatui::style::Color::Rgb(241, 191, 0)))]));
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled("          ", Style::default().bg(ratatui::style::Color::Rgb(170, 21, 27)))]));
                        } else if i == 1 {
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled(" ** ", Style::default().fg(ratatui::style::Color::White).bg(ratatui::style::Color::Rgb(0, 40, 104))), Span::styled("      ", Style::default().bg(ratatui::style::Color::Rgb(191, 10, 48)))]));
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled(" ** ", Style::default().fg(ratatui::style::Color::White).bg(ratatui::style::Color::Rgb(0, 40, 104))), Span::styled("      ", Style::default().bg(ratatui::style::Color::White))]));
                            content_text.push(Line::from(vec![Span::raw("   "), Span::styled("          ", Style::default().bg(ratatui::style::Color::Rgb(191, 10, 48)))]));
                        } else if i == 2 {
                            for _ in 0..3 {
                                content_text.push(Line::from(vec![
                                    Span::raw("   "),
                                    Span::styled("   ", Style::default().bg(ratatui::style::Color::Rgb(0, 85, 164))),
                                    Span::styled("    ", Style::default().bg(ratatui::style::Color::White)),
                                    Span::styled("   ", Style::default().bg(ratatui::style::Color::Rgb(239, 65, 53))),
                                ]));
                            }
                        }
                        content_text.push(Line::from(""));
                    }

                    let p_content = Paragraph::new(content_text).alignment(Alignment::Left);
                    f.render_widget(p_content, settings_chunks[1]);
                }
                1 => {
                    let style_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
                        .split(settings_chunks[1]);

                    let right_side = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                        .split(style_layout[1]);

                    let themes = vec!["Lip Gloss", "Ocean", "Retro", "Blush", "Cyberpunk", "Monokai", "Vercel"];
                    let mut content_text = vec![
                        Line::from(""),
                        Line::from(Span::styled(" Escoge un tema visual:", Style::default().fg(c.muted))),
                        Line::from(""),
                    ];
                    
                    for (i, t) in themes.iter().enumerate() {
                        let mut style = Style::default().fg(c.text);
                        let is_focused = app.settings_active_tab && app.settings_grid_field == 0;
                        if i == app.settings_theme_index && is_focused {
                            style = style.fg(c.primary).add_modifier(Modifier::BOLD).bg(c.muted);
                        } else if i == app.settings_theme_index {
                            style = style.fg(c.primary).add_modifier(Modifier::BOLD);
                        }
                        
                        let is_applied = i == app.state.theme.clone() as usize;
                        if is_applied {
                            content_text.push(Line::from(vec![
                                Span::raw("  "),
                                Span::styled("✓ ", Style::default().fg(c.success).add_modifier(Modifier::BOLD)),
                                Span::styled(format!("{} ", t), style),
                            ]));
                        } else {
                            content_text.push(Line::from(Span::styled(format!("    {} ", t), style)));
                        }
                    }

                    let p_content = Paragraph::new(content_text).alignment(Alignment::Left);
                    f.render_widget(p_content, style_layout[0]);

                    let items = vec![
                        format!(" Filas:    < {} >", app.pending_rows),
                        format!(" Columnas: < {} >", app.pending_cols),
                    ];
                    
                    let mut list_items = Vec::new();
                    for (i, item) in items.iter().enumerate() {
                        let is_grid_focused = app.settings_active_tab && app.settings_grid_field > 0;
                        let current_field = app.settings_grid_field.saturating_sub(1);
                        
                        let style = if is_grid_focused && i == current_field {
                            Style::default().fg(c.bg).bg(c.primary)
                        } else if app.settings_grid_field > 0 && i == current_field {
                            Style::default().fg(c.primary).add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(c.text)
                        };
                        
                        let prefix = if app.settings_grid_field > 0 && i == current_field { "➤" } else { " " };
                        let text = format!(" {} {}", prefix, item);
                        list_items.push(ListItem::new(text).style(style));
                    }
                    
                    let list = List::new(list_items);
                    
                    let grid_block = Block::default()
                        .title(" Dimensiones ")
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(c.muted));
                    
                    let p_warning = Paragraph::new(vec![
                        Line::from(Span::styled(" ⚠ Advertencia:", Style::default().fg(c.warning).add_modifier(Modifier::BOLD))),
                        Line::from(Span::styled(" Asegura que no haya personas en", Style::default().fg(c.warning))),
                        Line::from(Span::styled(" los puestos que desaparecerán.", Style::default().fg(c.warning))),
                    ]).alignment(Alignment::Left);
                    
                    let grid_layout = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Length(3), Constraint::Min(4)])
                        .split(grid_block.inner(right_side[1]));
                    
                    f.render_widget(grid_block, right_side[1]);
                    f.render_widget(list, grid_layout[0]);
                    f.render_widget(p_warning, grid_layout[1]);


                    use crate::app::Theme;
                    let hovered_theme = match app.settings_theme_index {
                        0 => Theme::LipGloss,
                        1 => Theme::Ocean,
                        2 => Theme::Retro,
                        3 => Theme::Blush,
                        4 => Theme::Cyberpunk,
                        5 => Theme::Monokai,
                        6 => Theme::Vercel,
                        _ => app.state.theme.clone(),
                    };
                    let prev_c = App::get_theme_colors(&hovered_theme);

                    let preview_block = Block::default();
                    
                    let mut preview_text = vec![
                        Line::from(""), 
                    ];
                    
                    let width = 24;
                    let height = 9;
                    
                    for y in 0..height {
                        let ty = y as f32 / (height - 1) as f32;
                        let mut line_spans = vec![];
                        for x in 0..width {
                            let tx = x as f32 / (width - 1) as f32;
                            
                            let top = lerp_color(prev_c.primary, prev_c.secondary, tx);
                            let bottom = lerp_color(prev_c.success, prev_c.warning, tx);
                            let final_color = lerp_color(top, bottom, ty);
                            
                            line_spans.push(Span::styled("  ", Style::default().bg(final_color)));
                        }
                        preview_text.push(Line::from(line_spans));
                    }

                    let p_preview = Paragraph::new(preview_text)
                        .block(preview_block)
                        .alignment(Alignment::Center);
                    
                    let preview_area = right_side[0].inner(ratatui::layout::Margin { vertical: 2, horizontal: 2 });
                    f.render_widget(p_preview, preview_area);
                }
                2 => {
                    let about_layout = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Length(12),
                            Constraint::Min(8),
                        ])
                        .split(settings_chunks[1]);

                    let top_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([
                            Constraint::Percentage(55),
                            Constraint::Percentage(45),
                        ])
                        .split(about_layout[0]);

                    let ascii_art = vec![
                        Line::from(Span::styled("  _______  _    _  _____ ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                        Line::from(Span::styled(" |__   __|| |  | ||_   _|", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                        Line::from(Span::styled("    | |   | |  | |  | |  ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                        Line::from(Span::styled("    | |   | |__| | _| |_ ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                        Line::from(Span::styled("    |_|    \\____/ |_____|", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                        Line::from(""),
                        Line::from(Span::styled(" O R G A N I Z A D O R   D E   P U E S T O S ", Style::default().fg(c.text))),
                        Line::from(""),
                        Line::from(Span::styled("                                              ", Style::default().bg(ratatui::style::Color::Rgb(252, 209, 22)))),
                        Line::from(Span::styled("                                              ", Style::default().bg(ratatui::style::Color::Rgb(252, 209, 22)))),
                        Line::from(Span::styled("                                              ", Style::default().bg(ratatui::style::Color::Rgb(0, 56, 147)))),
                        Line::from(Span::styled("                                              ", Style::default().bg(ratatui::style::Color::Rgb(206, 17, 38)))),
                    ];
                    let p_ascii = Paragraph::new(ascii_art).alignment(Alignment::Left);
                    
                    let ascii_area = top_layout[0].inner(ratatui::layout::Margin { vertical: 0, horizontal: 2 });
                    f.render_widget(p_ascii, ascii_area);

                    let top_info = vec![
                        Line::from(Span::styled("Gestor de Puestos (TUI)", Style::default().fg(c.text))),
                        Line::from(Span::styled("Para el control de salones.", Style::default().fg(c.text))),
                        Line::from(""),
                        Line::from(vec![
                            Span::styled("GitHub: ", Style::default().fg(c.text)), 
                            Span::styled("https://github.com/Rubiuscoffee", Style::default().fg(c.success))
                        ]),
                    ];
                    
                    let p_top_info = Paragraph::new(top_info)
                        .block(Block::default().title(" Info ").borders(Borders::ALL).border_style(Style::default().fg(c.muted)))
                        .alignment(Alignment::Left)
                        .wrap(Wrap { trim: true });
                    
                    let info_area = top_layout[1].inner(ratatui::layout::Margin { vertical: 0, horizontal: 1 });
                    f.render_widget(p_top_info, info_area);

                    let bottom_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([
                            Constraint::Percentage(55),
                            Constraint::Percentage(45),
                        ])
                        .split(ratatui::layout::Rect {
                            x: about_layout[1].x,
                            y: about_layout[1].y + 1,
                            width: about_layout[1].width,
                            height: about_layout[1].height.saturating_sub(1),
                        });

                    let about_text = vec![
                        Line::from(Span::styled("La herramienta de Organizador de Puestos", Style::default().fg(c.success))),
                        Line::from(Span::styled("nace como una sátira a la naciente", Style::default().fg(c.success))),
                        Line::from(Span::styled("necesidad que surge después de la", Style::default().fg(c.success))),
                        Line::from(Span::styled("tercera semana de estudio, donde cada", Style::default().fg(c.success))),
                        Line::from(Span::styled("estudiante debe saber dónde sentarse.", Style::default().fg(c.success))),
                    ];
                    let p_about = Paragraph::new(about_text)
                        .block(Block::default().title(" Acerca de ").borders(Borders::ALL).border_style(Style::default().fg(c.muted)))
                        .wrap(Wrap { trim: true });
                    
                    let about_area = bottom_layout[0].inner(ratatui::layout::Margin { vertical: 0, horizontal: 1 });
                    f.render_widget(p_about, about_area);

                    let details_text = vec![
                        Line::from(vec![Span::styled("Versión  ", Style::default().fg(c.primary)), Span::styled("1.0.0", Style::default().fg(c.text))]),
                        Line::from(vec![Span::styled("Autor    ", Style::default().fg(c.primary)), Span::styled("Brayan", Style::default().fg(c.text))]),
                        Line::from(vec![Span::styled("Lenguaje ", Style::default().fg(c.primary)), Span::styled("Rust", Style::default().fg(c.text))]),
                        Line::from(vec![Span::styled("Cajas    ", Style::default().fg(c.primary)), Span::styled("Ratatui", Style::default().fg(c.text))]),
                    ];
                    let p_details = Paragraph::new(details_text)
                        .block(Block::default().title(" Detalles ").borders(Borders::ALL).border_style(Style::default().fg(c.muted)))
                        .wrap(Wrap { trim: true });
                        
                    let details_area = bottom_layout[1].inner(ratatui::layout::Margin { vertical: 0, horizontal: 1 });
                    f.render_widget(p_details, details_area);
                }
                _ => {}
            }

            if app.theme_confirmation || app.action_confirmation || app.grid_confirmation {
                let confirm_area = centered_rect(50, 20, f.area());
                f.render_widget(Clear, confirm_area);
                
                let title = if app.theme_confirmation { 
                    " Confirmación de Tema " 
                } else if app.grid_confirmation {
                    " Confirmación de Cuadrícula "
                } else { 
                    " Confirmación de Acción " 
                };
                
                let confirm_block = Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Thick)
                    .border_style(Style::default().fg(c.warning));
                
                let question = if app.theme_confirmation {
                    "¿Estás seguro de que deseas aplicar este tema visual?".to_string()
                } else if app.grid_confirmation {
                    "¿Estás seguro de aplicar estas nuevas dimensiones?".to_string()
                } else {
                    match app.settings_action_index {
                        0 => format!("¿Estás seguro de vaciar todos los {} puestos?", app.state.rows * app.state.cols),
                        1 => "¿Asignar nombres aleatorios a todos los puestos vacíos?".to_string(),
                        2 => "¿Reasignar nombres aleatorios a todos los puestos?".to_string(),
                        3 => "¿Estás seguro de borrar todo el registro de acciones?".to_string(),
                        4 | 5 | 6 => "¿Deseas cambiar el idioma de la aplicación? (En desarrollo)".to_string(),
                        _ => "¿Estás seguro?".to_string(),
                    }
                };

                let confirm_text = vec![
                    Line::from(""),
                    Line::from(Span::styled(question, Style::default().fg(c.text))),
                    Line::from(""),
                    Line::from(""),
                    Line::from(vec![
                        Span::styled(" [S]í / Enter ", Style::default().bg(c.success).fg(c.bg).add_modifier(Modifier::BOLD)),
                        Span::raw("     "),
                        Span::styled(" [N]o / Esc ", Style::default().bg(c.warning).fg(c.bg).add_modifier(Modifier::BOLD)),
                    ]),
                ];
                let p = Paragraph::new(confirm_text)
                    .block(confirm_block)
                    .alignment(Alignment::Center);
                f.render_widget(p, confirm_area);
            }
        },
        CurrentScreen::Welcome => {
            let popup_area = centered_rect(60, 55, f.area());
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(" ✦ Bienvenido ✦ ")
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(c.primary));

            let inner = block.inner(popup_area);
            f.render_widget(block, popup_area);

            let content_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(6),
                    Constraint::Length(4),
                    Constraint::Length(2),
                    Constraint::Min(3),
                    Constraint::Length(2),
                ])
                .split(inner);

            let ascii = vec![
                Line::from(Span::styled("  _______  _    _  _____ ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                Line::from(Span::styled(" |__   __|| |  | ||_   _|", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                Line::from(Span::styled("    | |   | |  | |  | |  ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                Line::from(Span::styled("    | |   | |__| | _| |_ ", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                Line::from(Span::styled("    |_|    \\____/ |_____|", Style::default().fg(c.primary).add_modifier(Modifier::BOLD))),
                Line::from(""),
            ];
            f.render_widget(Paragraph::new(ascii).alignment(Alignment::Center), content_layout[0]);

            let flag = vec![
                Line::from(Span::styled("                                        ", Style::default().bg(ratatui::style::Color::Rgb(252, 209, 22)))),
                Line::from(Span::styled("                                        ", Style::default().bg(ratatui::style::Color::Rgb(252, 209, 22)))),
                Line::from(Span::styled("                                        ", Style::default().bg(ratatui::style::Color::Rgb(0, 56, 147)))),
                Line::from(Span::styled("                                        ", Style::default().bg(ratatui::style::Color::Rgb(206, 17, 38)))),
            ];
            f.render_widget(Paragraph::new(flag).alignment(Alignment::Center), content_layout[1]);

            let subtitle = vec![
                Line::from(""),
                Line::from(Span::styled("O R G A N I Z A D O R   D E   P U E S T O S", Style::default().fg(c.text).add_modifier(Modifier::BOLD))),
            ];
            f.render_widget(Paragraph::new(subtitle).alignment(Alignment::Center), content_layout[2]);

            let info = vec![
                Line::from(""),
                Line::from(Span::styled("Gestiona los puestos de tu salón de clases.", Style::default().fg(c.text))),
                Line::from(Span::styled("Asigna, libera, mueve e intercambia personas.", Style::default().fg(c.text))),
                Line::from(""),
                Line::from(vec![
                    Span::styled("Flechas", Style::default().fg(c.primary).add_modifier(Modifier::BOLD)),
                    Span::styled(" para navegar  •  ", Style::default().fg(c.muted)),
                    Span::styled("Enter", Style::default().fg(c.primary).add_modifier(Modifier::BOLD)),
                    Span::styled(" para asignar  •  ", Style::default().fg(c.muted)),
                    Span::styled("h", Style::default().fg(c.primary).add_modifier(Modifier::BOLD)),
                    Span::styled(" para ayuda", Style::default().fg(c.muted)),
                ]),
            ];
            f.render_widget(Paragraph::new(info).alignment(Alignment::Center), content_layout[3]);

            let prompt = vec![
                Line::from(Span::styled("Presiona cualquier tecla para continuar...", Style::default().fg(c.secondary).add_modifier(Modifier::ITALIC))),
            ];
            f.render_widget(Paragraph::new(prompt).alignment(Alignment::Center), content_layout[4]);
        },
        CurrentScreen::Help => {
            let popup_area = centered_rect(65, 65, f.area());
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(" Ayuda - Comandos ")
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(c.primary));

            let bindings: Vec<(&str, &str)> = vec![
                ("↑ ↓ ← →",    "Navegar por los puestos"),
                ("Enter",       "Asignar persona a un puesto vacío"),
                ("Del / Backspace", "Liberar el puesto seleccionado"),
                ("m",           "Mover/Intercambiar persona de puesto"),
                ("/  o  f",     "Buscar persona por nombre"),
                ("c",           "Abrir configuración"),
                ("h",           "Mostrar/ocultar esta ayuda"),
                ("q / Esc",     "Salir de la aplicación"),
            ];

            let mut content = vec![
                Line::from(""),
                Line::from(Span::styled("  Atajos de teclado disponibles:", Style::default().fg(c.text).add_modifier(Modifier::BOLD))),
                Line::from(""),
            ];

            for (key, desc) in &bindings {
                content.push(Line::from(vec![
                    Span::styled(format!("   {:>17}", key), Style::default().fg(c.primary).add_modifier(Modifier::BOLD)),
                    Span::styled("  │  ", Style::default().fg(c.muted)),
                    Span::styled(*desc, Style::default().fg(c.text)),
                ]));
                content.push(Line::from(Span::styled("   ─────────────────┼─────────────────────────────────────", Style::default().fg(c.muted))));
            }

            content.push(Line::from(""));
            content.push(Line::from(""));
            content.push(Line::from(vec![
                Span::styled("  En modo mover: ", Style::default().fg(c.warning).add_modifier(Modifier::BOLD)),
                Span::styled("Enter para soltar/intercambiar, Esc/m para cancelar", Style::default().fg(c.text)),
            ]));
            content.push(Line::from(""));
            content.push(Line::from(Span::styled("  Presiona Esc o h para cerrar", Style::default().fg(c.secondary).add_modifier(Modifier::ITALIC))));

            let p = Paragraph::new(content)
                .block(block)
                .wrap(Wrap { trim: true });
            f.render_widget(p, popup_area);
        },
        _ => {}
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn lerp_color(c1: ratatui::style::Color, c2: ratatui::style::Color, t: f32) -> ratatui::style::Color {
    if let (ratatui::style::Color::Rgb(r1, g1, b1), ratatui::style::Color::Rgb(r2, g2, b2)) = (c1, c2) {
        let r = (r1 as f32 + (r2 as f32 - r1 as f32) * t) as u8;
        let g = (g1 as f32 + (g2 as f32 - g1 as f32) * t) as u8;
        let b = (b1 as f32 + (b2 as f32 - b1 as f32) * t) as u8;
        ratatui::style::Color::Rgb(r, g, b)
    } else {
        c1
    }
}

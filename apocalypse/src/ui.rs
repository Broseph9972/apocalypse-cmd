use crate::app::{wrap_estimate, App, EMERGENCY_OPTIONS, RowKind, Tab};
use crate::setup;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

const ACCENT: Color = Color::LightRed;
const FOCUS: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;

const TITLE_ART: &str = r#" :::     :::::::::   ::::::::   ::::::::      :::     :::     :::   ::: :::::::::   ::::::::  :::::::::: 
       :+: :+:   :+:    :+: :+:    :+: :+:    :+:   :+: :+:   :+:     :+:   :+: :+:    :+: :+:    :+: :+:         
     +:+   +:+  +:+    +:+ +:+    +:+ +:+         +:+   +:+  +:+      +:+ +:+  +:+    +:+ +:+        +:+          
   +#++:++#++: +#++:++#+  +#+    +#+ +#+        +#++:++#++: +#+       +#++:   +#++:++#+  +#++:++#++ +#++:++#      
  +#+     +#+ +#+        +#+    +#+ +#+        +#+     +#+ +#+        +#+    +#+               +#+ +#+            
 #+#     #+# #+#        #+#    #+# #+#    #+# #+#     #+# #+#        #+#    #+#        #+#    #+# #+#             
###     ### ###         ########   ########  ###     ### ########## ###    ###         ########  ########## "#;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    app.width = area.width;

    let [topbar, main, footer] = vertical(area, &[4, 99, 1]);
    draw_topbar(frame, topbar, app);
    match app.page() {
        Tab::Home => draw_home(frame, main, app),
        Tab::Manual => draw_indexed(
            frame,
            main,
            " MANUAL ",
            &manual_titles(app),
            app.manual_sel,
            &mut app.manual_offset,
            app.content.manual[app.manual_sel].title.clone(),
            app.content.manual[app.manual_sel].body.clone(),
            app.manual_scroll,
        ),
        Tab::Guides => draw_indexed(
            frame,
            main,
            " GUIDES ",
            &guide_titles(app),
            app.guides_sel,
            &mut app.guides_offset,
            app.content.guides[app.guides_sel].title.clone(),
            app.content.guides[app.guides_sel].body(),
            app.guides_scroll,
        ),
        Tab::Terms => draw_indexed(
            frame,
            main,
            " TERMS ",
            &term_names(app),
            app.terms_sel,
            &mut app.terms_offset,
            app.content.terms[app.terms_sel].term.clone(),
            app.content.terms[app.terms_sel].def.clone(),
            app.terms_scroll,
        ),
        Tab::Llm => draw_llm(frame, main, app),
        Tab::Setup => draw_setup(frame, main, app),
    }
    draw_footer(frame, footer, app);
}

fn vertical(area: Rect, weights: &[u16]) -> [Rect; 3] {
    let l = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            weights
                .iter()
                .map(|w| {
                    if *w == 99 {
                        Constraint::Min(0)
                    } else {
                        Constraint::Length(*w)
                    }
                })
                .collect::<Vec<_>>(),
        )
        .split(area);
    [l[0], l[1], l[2]]
}

// ---------------------------------------------------------------------------
// Top bar
// ---------------------------------------------------------------------------

fn draw_topbar(frame: &mut Frame, area: Rect, app: &App) {
    let [buttons_row, title_row, tagline_row] = vertical(area, &[1, 1, 1]);

    let version = format!(" v{} ", env!("CARGO_PKG_VERSION"));
    let buttons = tab_buttons(app);
    let buttons_w: usize = buttons.iter().map(|s| s.width()).sum();
    let fill = area.width.saturating_sub(buttons_w as u16 + version.len() as u16 + 1);

    let mut top_line = buttons;
    top_line.push(Span::raw(" ".repeat(fill as usize)));
    top_line.push(Span::styled(version, Style::new().fg(DIM)));
    frame.render_widget(Paragraph::new(Line::from(top_line)), buttons_row);

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "APOCALYPSE",
            Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        title_row,
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            &app.tagline,
            Style::new().fg(DIM).add_modifier(Modifier::ITALIC),
        )]))
        .alignment(Alignment::Center),
        tagline_row,
    );
}

fn tab_buttons(app: &App) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (i, tab) in Tab::ALL.iter().enumerate() {
        let active = i == app.tab;
        let label = if active {
            format!(" » {} « ", tab.name())
        } else {
            format!(" [ {} ] ", tab.name())
        };
        let style = if active {
            Style::new().fg(ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(DIM)
        };
        spans.push(Span::styled(label, style));
    }
    spans
}

// ---------------------------------------------------------------------------
// Home
// ---------------------------------------------------------------------------

#[allow(clippy::vec_init_then_push)]
fn draw_home(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().border_type(BorderType::Rounded);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let inner = inner.inner(Margin {
        horizontal: 3,
        vertical: 1,
    });

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![Span::styled(
        &app.tagline,
        Style::new().fg(DIM).add_modifier(Modifier::ITALIC),
    )]));
    lines.push(Line::raw(""));
    lines.push(Line::raw(
        "Everything on this screen is stored on this computer. No wifi. No cloud. No ChatGPT.",
    ));
    lines.push(Line::raw("Use the arrow keys to move around. Here is what each page is for:"));
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled(
            "  » MANUAL ",
            Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "- teaches you how Linux works: the man command, the shell, files, permissions,",
            Style::new().fg(Color::Gray),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::raw("            "),
        Span::styled(
            "logs, networking, packages, booting, and more.",
            Style::new().fg(Color::Gray),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            "  » GUIDES ",
            Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "- step-by-step repairs: won't boot, no network, disk full, permission denied...",
            Style::new().fg(Color::Gray),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            "  » TERMS  ",
            Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "- plain-language glossary of every piece of jargon you will meet.",
            Style::new().fg(Color::Gray),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            "  » LLM    ",
            Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "- optional: talk to a small local AI (via Ollama) that knows these guides.",
            Style::new().fg(Color::Gray),
        ),
    ]));
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled(
            "  TIP  ",
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "Start with the MANUAL page. If something breaks, jump to GUIDES.",
            Style::new().fg(Color::Gray),
        ),
    ]));

    let [art_area, body_area] = v2(inner, 7);
    let art: Vec<&str> = TITLE_ART.lines().map(str::trim_end).collect();
    let maxw = art.iter().map(|l| l.len()).max().unwrap_or(0);
    let art_lines: Vec<Line> = art
        .iter()
        .map(|l| {
            Line::from(vec![Span::styled(
                format!("{l:<maxw$}"),
                Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
            )])
        })
        .collect();
    frame.render_widget(
        Paragraph::new(art_lines).alignment(Alignment::Center),
        art_area,
    );
    frame.render_widget(Paragraph::new(lines), body_area);
}

// ---------------------------------------------------------------------------
// Two-pane pages (Manual, Guides, Terms)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_indexed(
    frame: &mut Frame,
    area: Rect,
    left_title: &str,
    items: &[String],
    sel: usize,
    offset: &mut usize,
    detail_title: String,
    detail: String,
    scroll: usize,
) {
    let [left, right] = horizontal(area, &[32, 68]);

    let lblock = Block::bordered()
        .title(span_title(left_title))
        .border_type(BorderType::Rounded);
    let inner = lblock.inner(left);
    let (start, end) = list_window(items.len(), sel, inner.height as usize, offset);
    let list_items: Vec<ListItem> = items[start..end]
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let idx = start + i;
            let style = if idx == sel {
                Style::new()
                    .fg(Color::Black)
                    .bg(FOCUS)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::White)
            };
            ListItem::new(Line::from(vec![
                Span::raw(if idx == sel { " > " } else { "   " }),
                Span::styled(t.clone(), style),
            ]))
        })
        .collect();
    frame.render_widget(List::new(list_items).block(lblock), left);

    let inner_h = right.height.saturating_sub(2).max(1) as usize;
    let total = wrap_estimate(&detail, right.width.saturating_sub(2).max(1) as usize).len();
    let scroll = scroll.min(total.saturating_sub(inner_h));

    frame.render_widget(
        Paragraph::new(detail)
            .block(
                Block::bordered()
                    .title(span_title(&format!(" {detail_title} ")))
                    .border_type(BorderType::Rounded),
            )
            .wrap(Wrap { trim: true })
            .scroll((scroll as u16, 0)),
        right,
    );
}

// ---------------------------------------------------------------------------
// LLM page
// ---------------------------------------------------------------------------

fn draw_llm(frame: &mut Frame, area: Rect, app: &mut App) {
    let [left, right] = horizontal(area, &[32, 68]);

    // Left panel: models + actions.
    let rows = app.llm.rows();
    let lblock = Block::bordered()
        .title(span_title(" MODELS & TOOLS "))
        .border_type(BorderType::Rounded);
    let inner = lblock.inner(left);
    let (start, end) = list_window(rows.len(), app.llm.sel, inner.height as usize, &mut app.llm.sel_offset);
    let list_items: Vec<ListItem> = rows[start..end]
        .iter()
        .enumerate()
        .map(|(i, (kind, label))| {
            let idx = start + i;
            let is_sel = idx == app.llm.sel;
            let style = if is_sel {
                Style::new()
                    .fg(Color::Black)
                    .bg(FOCUS)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::White)
            };
            match kind {
                RowKind::Separator => ListItem::new(""),
                RowKind::Model => {
                    let cur = app.llm.current_model.as_deref() == Some(label.as_str());
                    let text = if cur {
                        format!(" ▶ {label}")
                    } else {
                        format!("   {label}")
                    };
                    ListItem::new(Line::from(vec![Span::styled(text, style)]))
                }
                RowKind::Action => ListItem::new(Line::from(vec![
                    Span::styled("   [", style),
                    Span::styled(label.clone(), style),
                    Span::styled("]", style),
                ])),
            }
        })
        .collect();
    frame.render_widget(List::new(list_items).block(lblock), left);

    // Right panel: status + chat + input.
    let [status, chat, input] = vertical(right, &[1, 99, 3]);

    let alive = app.llm.alive;
    let model = app
        .llm
        .selected_model()
        .unwrap_or_else(|| "(none)".to_string());
    let (base_text, base_style) = if let Some((_, label)) = &app.busy {
        (
            format!(" ··· {} ", label),
            Style::new()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else if alive {
        (
            format!(" ● ollama {} · model: {} ", app.llm.base_url, model),
            Style::new().fg(Color::Green),
        )
    } else {
        (
            format!(" ○ ollama not running ({}) · model: {} ", app.llm.base_url, model),
            Style::new().fg(Color::LightRed),
        )
    };
    let mut spans = vec![Span::styled(base_text, base_style)];
    if let Some(msg) = &app.status {
        spans.push(Span::styled(
            format!(" · {}", msg),
            Style::new()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)),
        status,
    );

    // Chat log, plus live output lines while busy.
    let mut chat_text = app.chat_text();
    if app.busy.is_some() {
        chat_text.push('\n');
        for l in app.busy_lines.iter().rev().take(8).rev() {
            chat_text.push_str(l);
            chat_text.push('\n');
        }
    }
    let cblock = Block::bordered()
        .title(span_title(" CONVERSATION "))
        .border_type(BorderType::Rounded);
    let inner = cblock.inner(chat);
    let inner_h = inner.height.saturating_sub(1) as usize;
    let total = wrap_estimate(&chat_text, inner.width.saturating_sub(2).max(1) as usize).len();
    let scroll = match app.llm.chat_scroll {
        None => total.saturating_sub(inner_h),
        Some(s) => s.min(total.saturating_sub(inner_h)),
    };
    frame.render_widget(
        Paragraph::new(chat_text)
            .block(cblock)
            .wrap(Wrap { trim: true })
            .scroll((scroll as u16, 0)),
        chat,
    );

    // Input box.
    let focus = app.llm.input_focus;
    let iblock = Block::bordered()
        .title(span_title(if focus {
            " TYPE YOUR QUESTION "
        } else {
            " INPUT - press Tab to type "
        }))
        .border_type(BorderType::Rounded)
        .border_style(if focus {
            Style::new().fg(FOCUS)
        } else {
            Style::new().fg(DIM)
        });
    let prefix = "> ";
    let content = format!("{prefix}{}", app.llm.input);
    frame.render_widget(Paragraph::new(content.clone()).block(iblock), input);
    if focus {
        let inner_in = input.inner(Margin {
            horizontal: 1,
            vertical: 1,
        });
        let col = (prefix.len() + app.llm.input.chars().count())
            .min(inner_in.width.saturating_sub(1) as usize);
        frame.set_cursor_position((inner_in.x + col as u16, inner_in.y));
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            app.footer_hint(),
            Style::new().fg(DIM),
        )]))
        .alignment(Alignment::Left),
        area,
    );
}

// ---------------------------------------------------------------------------
// Setup wizard
// ---------------------------------------------------------------------------

fn draw_setup(frame: &mut Frame, area: Rect, app: &App) {
    let [titlebar, body] = v2(area, 1);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                " SETUP ",
                Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
            ),
            Span::styled("— get ready for when it goes dark", Style::new().fg(DIM)),
        ])),
        titlebar,
    );

    let storage_h: u16 = match app.setup.step {
        2 | 3 | 5 => storage_height(app),
        _ => 0,
    };
    let [top, storage] = v_bottom(body, storage_h);
    draw_setup_top(frame, top, app);
    if storage_h > 0 {
        draw_storage(frame, storage, app);
    }
}

fn draw_setup_top(frame: &mut Frame, area: Rect, app: &App) {
    let mut lines: Vec<Line> = Vec::new();
    let s = &app.setup;
    match s.step {
        0 => {
            lines.push(Line::from(vec![
                Span::styled(
                    "Welcome. This one-time setup gets the app ready for when the lights go out:",
                    Style::new().fg(Color::White),
                ),
            ]));
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "  - a self-running package you can carry on a USB stick",
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::from(Span::styled(
                "  - the offline AI helper (Ollama + a small model)",
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::from(Span::styled(
                "  - which emergency knowledge to keep around",
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "Nothing is installed or changed until you finish.",
                Style::new().fg(DIM),
            )));
            lines.push(Line::raw(""));
            push_option(&mut lines, 0, 0, "Continue", "");
        }
        1 => {
            push_question(
                &mut lines,
                "Make a self-running package of this app to carry around?",
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                "Yes — one file that unpacks and runs itself",
                "needs only 'gzip' on the machine you use it on",
            );
            push_option(
                &mut lines,
                s.sel,
                0,
                "No — keep it as a folder",
                "you can always make one later",
            );
        }
        2 => {
            push_question(
                &mut lines,
                "Install Ollama (the offline AI server) and its dependencies?",
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                "Yes — download once now, works forever offline after that",
                "about 2.5 GB of disk space",
            );
            push_option(
                &mut lines,
                s.sel,
                0,
                "No — skip the AI helper",
                "the manual and guides still work fine",
            );
            if s.sel == 1 {
                lines.push(Line::raw(""));
                if s.ollama_bin {
                    lines.push(Line::from(Span::styled(
                        "  Ollama is already installed.  ✓",
                        Style::new().fg(Color::Green),
                    )));
                } else {
                    lines.push(Line::from(Span::styled(
                        format!("  Your system: {} ({})", setup::distro_name(s.pm), s.pm),
                        Style::new().fg(Color::Gray),
                    )));
                    lines.push(Line::from(Span::styled(
                        "  Recommended install command:",
                        Style::new().fg(Color::Gray),
                    )));
                    lines.push(Line::from(Span::styled(
                        format!("    $ {}", setup::install_command(s.pm)),
                        Style::new().fg(Color::Yellow),
                    )));
                    lines.push(Line::from(Span::styled(
                        "  Press i to run it now (needs internet while you prepare).",
                        Style::new().fg(DIM),
                    )));
                }
            }
        }
        3 => {
            push_question(&mut lines, "Which AI model should it use?");
            push_option(
                &mut lines,
                s.sel,
                0,
                "Auto — let it pick from this machine",
                "checks your CPU, RAM and GPU",
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                format!("Super small ({})", setup::SMALL_MODEL),
                "about 0.4 GB, runs on almost anything",
            );
            push_option(
                &mut lines,
                s.sel,
                2,
                format!("Medium ({})", setup::MEDIUM_MODEL),
                "about 2 GB, better answers, wants ~8 GB RAM",
            );
            lines.push(Line::raw(""));
            let hw = &s.hw;
            lines.push(Line::from(Span::styled(
                format!(
                    "  This machine: {} CPUs · {} GB RAM · GPU: {} → recommended: {}",
                    hw.cpus,
                    hw.ram_mb / 1024,
                    if hw.gpu { "yes" } else { "no" },
                    setup::recommend(hw),
                ),
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::from(Span::styled(
                "  Press i to download the chosen model now (needs Ollama running).",
                Style::new().fg(DIM),
            )));
        }
        4 => {
            push_question(
                &mut lines,
                "What should this app keep for emergencies?  (Space to tick)",
            );
            for (i, (name, desc)) in EMERGENCY_OPTIONS.iter().enumerate() {
                push_check(
                    &mut lines,
                    s.sel,
                    i,
                    name,
                    desc,
                    s.emergency.get(i).copied().unwrap_or(false),
                );
            }
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "  The guides are already in this app. These choices tell it what else to keep.",
                Style::new().fg(DIM),
            )));
        }
        5 => {
            let rec = setup::recommend(&s.hw);
            let model = match s.model_choice.as_str() {
                "small" => format!("Super small ({})", setup::SMALL_MODEL),
                "medium" => format!("Medium ({})", setup::MEDIUM_MODEL),
                _ => format!(
                    "Auto → {} ({})",
                    rec,
                    if rec == "medium" {
                        setup::MEDIUM_MODEL
                    } else {
                        setup::SMALL_MODEL
                    },
                ),
            };
            let emergency: Vec<String> = s
                .emergency
                .iter()
                .enumerate()
                .filter_map(|(i, on)| {
                    if *on {
                        Some(EMERGENCY_OPTIONS[i].0.to_string())
                    } else {
                        None
                    }
                })
                .collect();
            let emergency = if emergency.is_empty() {
                "none".to_string()
            } else {
                emergency.join(", ")
            };
            lines.push(Line::from(vec![
                Span::styled("  Package:  ", Style::new().fg(FOCUS)),
                Span::styled(
                    if s.zip {
                        "self-running file"
                    } else {
                        "no"
                    },
                    Style::new().fg(Color::White),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Ollama:   ", Style::new().fg(FOCUS)),
                Span::styled(
                    if s.ollama { "install it" } else { "skip it" },
                    Style::new().fg(Color::White),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Model:    ", Style::new().fg(FOCUS)),
                Span::styled(model, Style::new().fg(Color::White)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("  Emergency:", Style::new().fg(FOCUS)),
                Span::styled(emergency, Style::new().fg(Color::White)),
            ]));
            lines.push(Line::raw(""));
            push_option(&mut lines, s.sel, 0, "Finish setup", "saves settings and builds the package");
            if s.done {
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled("  Done ✓  ", Style::new().fg(Color::Green)),
                    Span::styled(s.msg.clone(), Style::new().fg(Color::Gray)),
                ]));
            }
        }
        _ => {}
    }

    if let Some((_, label)) = &app.busy {
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![Span::styled(
            format!("  ··· {} ", label),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )]));
        for l in app.busy_lines.iter().rev().take(4).rev() {
            lines.push(Line::from(Span::styled(
                format!("     {}", l),
                Style::new().fg(DIM),
            )));
        }
    }

    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        area.inner(Margin {
            horizontal: 2,
            vertical: 1,
        }),
    );
}

fn push_question(lines: &mut Vec<Line<'static>>, q: &str) {
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled("Q: ", Style::new().fg(FOCUS).add_modifier(Modifier::BOLD)),
        Span::styled(q.to_string(), Style::new().fg(Color::White)),
    ]));
    lines.push(Line::raw(""));
}

fn push_option(lines: &mut Vec<Line<'static>>, sel: usize, idx: usize, label: impl Into<String>, hint: &str) {
    let is_sel = idx == sel;
    let style = if is_sel {
        Style::new()
            .fg(Color::Black)
            .bg(FOCUS)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(Color::White)
    };
    lines.push(Line::from(vec![
        Span::raw(if is_sel { " > " } else { "   " }),
        Span::styled(label.into(), style),
    ]));
    if !hint.is_empty() {
        lines.push(Line::from(vec![
            Span::raw("     "),
            Span::styled(hint.to_string(), Style::new().fg(DIM)),
        ]));
    }
}

fn push_check(
    lines: &mut Vec<Line<'static>>,
    sel: usize,
    idx: usize,
    label: &str,
    hint: &str,
    checked: bool,
) {
    let is_sel = idx == sel;
    let style = if is_sel {
        Style::new()
            .fg(Color::Black)
            .bg(FOCUS)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(Color::White)
    };
    lines.push(Line::from(vec![
        Span::raw(if is_sel { " > " } else { "   " }),
        Span::styled(if checked { "[x]" } else { "[ ]" }, style),
        Span::raw(" "),
        Span::styled(label.to_string(), style),
    ]));
    if !hint.is_empty() {
        lines.push(Line::from(vec![
            Span::raw("     "),
            Span::styled(hint.to_string(), Style::new().fg(DIM)),
        ]));
    }
}

// ---------------------------------------------------------------------------
// Storage graph
// ---------------------------------------------------------------------------

fn resolved_model(app: &App) -> &'static str {
    let c: &str = match (app.setup.step, app.setup.sel) {
        (3, 1) => "small",
        (3, 2) => "medium",
        _ => &app.setup.model_choice,
    };
    match c {
        "small" => "small",
        "medium" => "medium",
        _ => setup::recommend(&app.setup.hw),
    }
}

fn storage_height(app: &App) -> u16 {
    if app.setup.disks.is_empty() {
        return 2;
    }
    let other = app.setup.disks.len().saturating_sub(1).min(2);
    let mut h = 4; // main disk title, bar, legend, blank
    if other > 0 {
        h += 1 + other + 1; // OTHER DRIVES header, rows, blank
    }
    h += 1 + planned_items(app).len() * 2 + 1; // PLANNED header, item rows, blank
    (h + 2) as u16 // margins
}

fn planned_items(app: &App) -> Vec<(&'static str, u64)> {
    let mut v = Vec::new();
    if app.setup.ollama {
        v.push(("Ollama server", setup::OLLAMA_RUNTIME_BYTES));
    }
    let (name, size) = match resolved_model(app) {
        "medium" => (
            "Model (medium qwen2.5:3b)",
            setup::MEDIUM_MODEL_BYTES,
        ),
        _ => ("Model (small qwen2.5:0.5b)", setup::SMALL_MODEL_BYTES),
    };
    v.push((name, size));
    v
}

fn planned_bytes(app: &App) -> u64 {
    planned_items(app).iter().map(|(_, s)| s).sum()
}

fn draw_storage(frame: &mut Frame, area: Rect, app: &App) {
    let mut lines: Vec<Line> = Vec::new();
    let inner_w = area.width.saturating_sub(6).max(10);
    let main = app
        .setup
        .disks
        .iter()
        .find(|d| d.mount == app.setup.main_mount)
        .or_else(|| app.setup.disks.first());

    if let Some(disk) = main {
        let planned = planned_bytes(app);
        let free_after = disk.free.saturating_sub(planned);
        lines.push(Line::from(vec![
            Span::styled(
                "  MAIN DISK ",
                Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{}  ({} total)", disk.mount, gb(disk.total)),
                Style::new().fg(DIM),
            ),
        ]));
        lines.push(color_bar(
            inner_w,
            &[
                (disk.used, Color::DarkGray),
                (planned, Color::Yellow),
                (free_after, Color::Green),
            ],
        ));
        lines.push(Line::from(Span::styled(
            format!(
                "  {} used · {} free · {} free after installs",
                gb(disk.used),
                gb(disk.free),
                gb(free_after)
            ),
            Style::new().fg(Color::Gray),
        )));
        lines.push(Line::raw(""));

        let others: Vec<&setup::Disk> = app
            .setup
            .disks
            .iter()
            .filter(|d| d.mount != disk.mount)
            .collect();
        if !others.is_empty() {
            lines.push(Line::from(Span::styled(
                "  OTHER DRIVES",
                Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
            )));
            for d in others.iter().take(2) {
                let label = format!("  {} ", trim_mount(&d.mount));
                let mut row = vec![Span::styled(label, Style::new().fg(DIM))];
                row.extend(color_bar_spans(
                    inner_w.saturating_sub(26),
                    &[(d.used, Color::DarkGray), (d.free, Color::Green)],
                ));
                row.push(Span::styled(
                    format!("  {} free", gb(d.free)),
                    Style::new().fg(Color::Gray),
                ));
                lines.push(Line::from(row));
            }
            lines.push(Line::raw(""));
        }

        lines.push(Line::from(vec![
            Span::styled(
                "  PLANNED ",
                Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
            ),
            Span::styled("(yellow in the bar above)", Style::new().fg(DIM)),
        ]));
        for (name, size) in planned_items(app) {
            let col = fit_color(disk.free, size);
            let after = disk.free.saturating_sub(size);
            let bar = color_bar(
                inner_w.saturating_sub(26),
                &[
                    (size, col),
                    (after, if size > disk.free { Color::LightRed } else { Color::Green }),
                ],
            );
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {name:<20} "),
                    Style::new().fg(Color::White),
                ),
                Span::styled(
                    format!("+{}  →  {} free", gb(size), gb(after)),
                    Style::new().fg(col).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(bar);
        }
        lines.push(Line::raw(""));
    } else {
        lines.push(Line::from(Span::styled(
            "  STORAGE — could not read disk usage.",
            Style::new().fg(Color::LightRed),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines),
        area.inner(Margin {
            horizontal: 1,
            vertical: 1,
        }),
    );
}

fn trim_mount(m: &str) -> &str {
    if m.len() <= 22 { m } else { &m[..22] }
}

fn gb(b: u64) -> String {
    if b >= 1_000_000_000 {
        format!("{:.1} GB", b as f64 / 1e9)
    } else {
        format!("{:.0} MB", b as f64 / 1e6)
    }
}

fn fit_color(free: u64, size: u64) -> Color {
    let after = free.saturating_sub(size);
    if size > free || after < 1_000_000_000 {
        Color::LightRed
    } else if after < 5_000_000_000 {
        Color::Yellow
    } else {
        Color::Green
    }
}

/// One row of bar cells: each (size, color) becomes a proportional block of
/// `█`, leftover space is dim `░`.
fn color_bar(width: u16, parts: &[(u64, Color)]) -> Line<'static> {
    let spans = color_bar_spans(width, parts);
    Line::from(spans)
}

fn color_bar_spans(width: u16, parts: &[(u64, Color)]) -> Vec<Span<'static>> {
    let total: u64 = parts.iter().map(|(s, _)| *s).sum();
    let total = total.max(1);
    let w = width as usize;
    let mut spans = Vec::new();
    let mut filled = 0usize;
    for (size, color) in parts {
        let n = ((*size as f64 / total as f64) * w as f64).round() as usize;
        let n = n.min(w.saturating_sub(filled));
        if n > 0 {
            spans.push(Span::styled("█".repeat(n), Style::new().fg(*color)));
            filled += n;
        }
    }
    if filled < w {
        spans.push(Span::styled(
            "░".repeat(w.saturating_sub(filled)),
            Style::new().fg(DIM),
        ));
    }
    spans
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn horizontal(area: Rect, weights: &[u16]) -> [Rect; 2] {
    let l = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            weights
                .iter()
                .map(|w| Constraint::Percentage(*w))
                .collect::<Vec<_>>(),
        )
        .split(area);
    [l[0], l[1]]
}

fn v2(area: Rect, top: u16) -> [Rect; 2] {
    let l = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(top), Constraint::Min(0)])
        .split(area);
    [l[0], l[1]]
}

fn v_bottom(area: Rect, bottom: u16) -> [Rect; 2] {
    let l = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(bottom)])
        .split(area);
    [l[0], l[1]]
}

fn span_title(s: &str) -> Span<'static> {
    Span::styled(
        s.to_string(),
        Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
    )
}

fn list_window(len: usize, sel: usize, height: usize, offset: &mut usize) -> (usize, usize) {
    if height == 0 || len == 0 {
        return (0, 0);
    }
    let mut off = *offset;
    if sel < off {
        off = sel;
    } else if sel >= off + height {
        off = sel.saturating_sub(height - 1);
    }
    *offset = off;
    let end = (off + height).min(len);
    (off, end)
}

fn manual_titles(app: &App) -> Vec<String> {
    app.content.manual.iter().map(|s| s.title.clone()).collect()
}

fn guide_titles(app: &App) -> Vec<String> {
    app.content.guides.iter().map(|s| s.title.clone()).collect()
}

fn term_names(app: &App) -> Vec<String> {
    app.content.terms.iter().map(|s| s.term.clone()).collect()
}

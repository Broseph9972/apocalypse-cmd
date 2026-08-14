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
    let [art_area, body_area] = v2(inner, 7);
    let body = body_area.inner(Margin {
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
    frame.render_widget(Paragraph::new(lines), body);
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
        2..=5 => storage_height(app),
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
            push_option(&mut lines, 0, 0, "Continue", "", false);
        }
        1 => {
            push_question(
                &mut lines,
                "Make a self-running package of this app to carry around?",
            );
            push_option(
                &mut lines,
                s.sel,
                0,
                "No — keep it as a folder",
                "you can always make one later",
                false,
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                "Yes — one file that unpacks and runs itself",
                "needs only 'gzip' on the machine you use it on",
                true,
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
                0,
                "No — skip the AI helper",
                "the manual and guides still work fine",
                false,
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                "Yes — download once now, works forever offline after that",
                "about 2.5 GB of disk space",
                true,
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
                        "  It gets installed when you finish. Press i to run it now.",
                        Style::new().fg(DIM),
                    )));
                }
            }
        }
        3 => {
            push_question(
                &mut lines,
                "Which AI model should it use?  (Auto runs a quick test)",
            );
            push_option(
                &mut lines,
                s.sel,
                0,
                "Auto — run a quick test and pick for this machine",
                "benchmarks your CPU, RAM and GPU",
                true,
            );
            push_option(
                &mut lines,
                s.sel,
                1,
                format!("Low ({})", setup::LOW_MODEL),
                "about 0.4 GB, runs on almost anything",
                false,
            );
            push_option(
                &mut lines,
                s.sel,
                2,
                format!("Medium ({})", setup::MEDIUM_MODEL),
                "about 2 GB, better answers, wants ~8 GB RAM",
                false,
            );
            push_option(
                &mut lines,
                s.sel,
                3,
                format!("High ({})", setup::HIGH_MODEL),
                "about 4.7 GB, best answers, wants a fast machine",
                false,
            );
            lines.push(Line::raw(""));
            let p = &s.perf;
            let picked = setup::tier(p);
            lines.push(Line::from(Span::styled(
                format!(
                    "  This machine: {} CPUs · {} GB RAM · GPU: {} · test: {} ops/s → picks: {}",
                    p.cpus,
                    p.ram_mb / 1024,
                    if p.gpu { "yes" } else { "no" },
                    fmt_score(p.score),
                    setup::tier_label(picked),
                ),
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::from(Span::styled(
                format!(
                    "  {} model: {}",
                    setup::tier_label(picked),
                    setup::tier_model(picked),
                ),
                Style::new().fg(Color::Gray),
            )));
            lines.push(Line::from(Span::styled(
                "  It downloads when you finish (needs internet then).",
                Style::new().fg(DIM),
            )));
        }
        4 => {
            push_question(
                &mut lines,
                "What should this app keep for emergencies?  (Space to tick)",
            );
            for (i, (name, desc, _size, rec, _color)) in EMERGENCY_OPTIONS.iter().enumerate() {
                push_check(
                    &mut lines,
                    s.sel,
                    i,
                    name,
                    desc,
                    s.emergency.get(i).copied().unwrap_or(false),
                    *rec,
                );
            }
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "  The guides are already in this app. These choices tell it what else to keep.",
                Style::new().fg(DIM),
            )));
        }
        5 => {
            let picked = setup::tier(&s.perf);
            let model = match s.model_choice.as_str() {
                "low" => format!("Low ({})", setup::LOW_MODEL),
                "medium" => format!("Medium ({})", setup::MEDIUM_MODEL),
                "high" => format!("High ({})", setup::HIGH_MODEL),
                _ => format!(
                    "Auto → {} ({})",
                    setup::tier_label(picked),
                    setup::tier_model(picked),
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
            push_option(
                &mut lines,
                s.sel,
                0,
                "Finish setup",
                "saves settings, builds the package and installs the AI",
                false,
            );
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

fn push_option(
    lines: &mut Vec<Line<'static>>,
    sel: usize,
    idx: usize,
    label: impl Into<String>,
    hint: &str,
    rec: bool,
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
        Span::styled(label.into(), style),
    ]));
    if !hint.is_empty() || rec {
        let mut spans = vec![Span::raw("     ")];
        if !hint.is_empty() {
            spans.push(Span::styled(hint.to_string(), Style::new().fg(DIM)));
        }
        if rec {
            spans.push(Span::styled(
                " ✦ Recommended in a real apocalypse",
                Style::new().fg(Color::Yellow),
            ));
        }
        lines.push(Line::from(spans));
    }
}

fn push_check(
    lines: &mut Vec<Line<'static>>,
    sel: usize,
    idx: usize,
    label: &str,
    hint: &str,
    checked: bool,
    rec: bool,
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
        if rec {
            Span::styled(
                " ✦ Recommended in a real apocalypse",
                if is_sel {
                    style
                } else {
                    Style::new().fg(Color::Yellow)
                },
            )
        } else {
            Span::raw("")
        },
    ]));
    if !hint.is_empty() {
        lines.push(Line::from(vec![
            Span::raw("     "),
            Span::styled(hint.to_string(), Style::new().fg(DIM)),
        ]));
    }
}

// ---------------------------------------------------------------------------
// Storage bar
// ---------------------------------------------------------------------------

fn storage_height(app: &App) -> u16 {
    if app.setup.disks.is_empty() {
        return 2;
    }
    let mut h = 4; // title, bar, planned legend, summary
    if planned_over(app).is_some() {
        h += 1; // warning line
    }
    (h + 2) as u16 // margins
}

/// Short label for an emergency module used inside the bar.
fn short_label(name: &str) -> &str {
    if name.starts_with("wikipedia") {
        "Wikipedia"
    } else {
        name.split_whitespace().next().unwrap_or(name)
    }
}

/// The model tier that the current choice (or Auto) resolves to.
fn resolved_tier(app: &App) -> &'static str {
    match (app.setup.step, app.setup.sel) {
        (3, 1) => "low",
        (3, 2) => "medium",
        (3, 3) => "high",
        _ => match app.setup.model_choice.as_str() {
            "low" => "low",
            "medium" => "medium",
            "high" => "high",
            _ => setup::tier(&app.setup.perf),
        },
    }
}

/// Everything the install will add: (label, bytes, bar color).
fn planned_segments(app: &App) -> Vec<(String, u64, Color)> {
    let mut v = Vec::new();
    if app.setup.ollama {
        v.push((
            "Ollama".to_string(),
            setup::OLLAMA_RUNTIME_BYTES,
            Color::Yellow,
        ));
    }
    v.push((
        "Model".to_string(),
        setup::tier_bytes(resolved_tier(app)),
        Color::Magenta,
    ));
    for (i, on) in app.setup.emergency.iter().enumerate() {
        if *on {
            let (name, _desc, size, _rec, color) = EMERGENCY_OPTIONS[i];
            v.push((short_label(name).to_string(), size, color));
        }
    }
    v
}

fn planned_bytes(app: &App) -> u64 {
    planned_segments(app).iter().map(|(_, s, _)| *s).sum()
}

/// If the plan doesn't fit on the main disk, return the overrun in bytes.
fn planned_over(app: &App) -> Option<u64> {
    let disk = app
        .setup
        .disks
        .iter()
        .find(|d| d.mount == app.setup.main_mount)
        .or_else(|| app.setup.disks.first())?;
    let planned = planned_bytes(app);
    (planned > disk.free).then(|| planned - disk.free)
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
        let segs = planned_segments(app);
        let planned: u64 = segs.iter().map(|(_, s, _)| *s).sum();
        let free_after = disk.free.saturating_sub(planned);

        lines.push(Line::from(vec![
            Span::styled(
                "  STORAGE  ",
                Style::new().fg(FOCUS).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{}  ({} total)", disk.mount, gb(disk.total)),
                Style::new().fg(DIM),
            ),
        ]));

        let mut parts: Vec<(String, u64, Color)> = Vec::new();
        parts.push(("used".to_string(), disk.used, Color::DarkGray));
        parts.extend(segs.clone());
        parts.push(("free".to_string(), free_after, Color::Green));
        lines.push(labeled_bar(inner_w, &parts));

        // Legend of what the install adds, color-coded to the bar.
        let mut spans = vec![Span::raw("  ")];
        for (i, (name, size, color)) in segs.iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw(" · "));
            }
            spans.push(Span::styled(
                format!("+{} {}", gb(*size), name),
                Style::new().fg(*color).add_modifier(Modifier::BOLD),
            ));
        }
        if !segs.is_empty() {
            lines.push(Line::from(spans));
        }

        lines.push(Line::from(Span::styled(
            format!(
                "  {} used · {} free · {} free after installs",
                gb(disk.used),
                gb(disk.free),
                gb(free_after)
            ),
            Style::new().fg(Color::Gray),
        )));

        if let Some(_over) = planned_over(app) {
            lines.push(Line::from(vec![
                Span::styled(
                    "  ! ",
                    Style::new()
                        .fg(Color::LightRed)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "Needs {} but only {} are free — pick smaller modules or skip the AI.",
                        gb(planned),
                        gb(disk.free),
                    ),
                    Style::new().fg(Color::LightRed),
                ),
            ]));
        }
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

/// One bar row: each part becomes a colored block with a `│` divider between
/// segments. A segment wide enough shows its label, otherwise just the color.
fn labeled_bar(width: u16, parts: &[(String, u64, Color)]) -> Line<'static> {
    let w = width as usize;
    let total: u64 = parts.iter().map(|(_, s, _)| *s).sum();
    let total = total.max(1);
    let n_seg = parts.len();
    let cells = w.saturating_sub(n_seg.saturating_sub(1)).max(1);

    let mut seg_w: Vec<usize> = Vec::new();
    let mut sum = 0usize;
    for (i, (_, s, _)) in parts.iter().enumerate() {
        let n = ((*s as f64 / total as f64) * cells as f64).round() as usize;
        let n = n.max(1).min(cells.saturating_sub(sum));
        seg_w.push(n);
        sum += n;
        if i == n_seg - 1 {
            let extra = cells.saturating_sub(sum);
            if let Some(last) = seg_w.last_mut() {
                *last += extra;
            }
        }
    }

    let mut spans = Vec::new();
    for (i, ((label, _, color), n)) in parts.iter().zip(seg_w.iter()).enumerate() {
        let style = Style::new().bg(*color).fg(contrast_fg(*color));
        let lw = label.chars().count();
        if *n >= lw + 2 {
            let pad = (*n - lw) / 2;
            let mut seg = String::new();
            seg.push_str(&" ".repeat(pad));
            seg.push_str(label);
            seg.push_str(&" ".repeat(*n - pad - lw));
            spans.push(Span::styled(seg, style));
        } else {
            spans.push(Span::styled(" ".repeat(*n), style));
        }
        if i < n_seg - 1 {
            spans.push(Span::styled("│", Style::new().fg(Color::White)));
        }
    }
    Line::from(spans)
}

/// A foreground color that stays readable on the given background.
fn contrast_fg(bg: Color) -> Color {
    match bg {
        Color::Black | Color::DarkGray | Color::Red | Color::Green | Color::Yellow
        | Color::Blue | Color::Magenta | Color::Cyan => Color::White,
        _ => Color::Black,
    }
}

fn fmt_score(score: u64) -> String {
    if score >= 1_000_000_000 {
        format!("{:.1}B", score as f64 / 1e9)
    } else if score >= 1_000_000 {
        format!("{:.1}M", score as f64 / 1e6)
    } else {
        score.to_string()
    }
}

fn gb(b: u64) -> String {
    if b >= 1_000_000_000 {
        format!("{:.1} GB", b as f64 / 1e9)
    } else {
        format!("{:.0} MB", b as f64 / 1e6)
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::data::{AppConfig, Content};
    use crate::setup::Disk;

    #[test]
    fn warning_when_plan_exceeds_free_space() {
        let mut app = App::new(Content::load(), AppConfig::default());
        app.setup.model_choice = "high".to_string();
        app.setup.main_mount = "/home".to_string();
        app.setup.disks = vec![Disk {
            mount: "/home".to_string(),
            total: 100_000_000_000,
            used: 95_000_000_000,
            free: 3_000_000_000,
        }];
        assert!(planned_over(&app).is_some());
    }

    #[test]
    fn no_warning_when_plan_fits() {
        let mut app = App::new(Content::load(), AppConfig::default());
        app.setup.main_mount = "/home".to_string();
        app.setup.disks = vec![Disk {
            mount: "/home".to_string(),
            total: 1_000_000_000_000,
            used: 100_000_000_000,
            free: 900_000_000_000,
        }];
        assert!(planned_over(&app).is_none());
    }
}

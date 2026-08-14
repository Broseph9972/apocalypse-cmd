use crate::app::{wrap_estimate, App, RowKind, Tab};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

const ACCENT: Color = Color::LightRed;
const FOCUS: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;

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
    lines.push(Line::from(vec![
        Span::styled(
            "APOCALYPSE",
            Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   offline survival manual", Style::new().fg(DIM)),
    ]));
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

    frame.render_widget(Paragraph::new(lines), inner);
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

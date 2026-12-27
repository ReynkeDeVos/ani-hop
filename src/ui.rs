use crate::anilist::Media;
use crate::kitty;
use crate::playback::AttemptKind;
use crate::preview::{self, Shown};
use crate::{App, DeleteTarget, EpMode, Input, PIN_REDIRECT, Pending, ShowRow, View, ani};
use ratatui::prelude::*;
use ratatui::widgets::{
    Block, BorderType, Clear, HighlightSpacing, List, ListItem, ListState, Paragraph, Wrap,
};

// ANSI colors on purpose: they follow the terminal (and Omarchy) theme.
pub const ACCENT: Color = Color::Magenta;
pub const MATCH: Color = Color::Cyan;
/// Borders, rules and separators, not text: color 8 is below 3:1 on most Omarchy themes, and
/// 1.5:1 on some.
pub const LINE: Color = Color::DarkGray;
/// Text to read that steps back: a mid gray, the one thing at 3:1 or better on every Omarchy
/// theme, light and dark. Ghostty's faint falls under 2:1 on all the light ones.
pub const SOFT: Style = Style::new().fg(Color::Indexed(244));

/// Style for an AniDB episode rating (tenths, 1..=100): quiet on ordinary episodes so watched
/// rows don't outshine the cursor, and in the score's yellow on standouts (bold at 9.0+). ANSI
/// colors and `SOFT` only, so switching light and dark terminal themes stays readable.
pub fn rating_style(tenths: u8) -> Style {
    match tenths {
        90.. => Style::new().fg(Color::Yellow).bold(),
        80.. => Style::new().fg(Color::Yellow),
        _ => SOFT,
    }
}

/// the row under the cursor
const SELECTED: Style = Style::new().add_modifier(Modifier::BOLD);
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const LOGO: [&str; 2] = ["▄▀█ █▄ █ █ ▄▄ █ █ █▀█ █▀█", "█▀█ █ ▀█ █    █▀█ █▄█ █▀▀"];
const SHADES: [&str; 4] = ["░", "▒", "▓", "█"];
const BOOT_MS: u128 = 240;
const POP_MS: u128 = 160;
/// The menu's panel at most, for rows of about 60 columns: wider and what a row says on its
/// right is too far from its name to read as one. The preview gets the rest.
const MENU_MAX: u16 = 64;

pub fn render(app: &mut App, f: &mut Frame) {
    let [head, body, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(f.area());
    let screen = app.screen();
    let (left, right) = split(body, question(screen).filter(|_| widens(&screen.view)));
    header(app, f, head);
    menu(app, f, left);
    if let Some(right) = right {
        preview(app, f, right);
    }
    footer(app, f, foot);
    starting(app, f);
    boot(app, f.buffer_mut());
}

// Effects never hide content for long: speed first, the shine comes on top.
pub fn effects_running(app: &App) -> bool {
    booting(app) || app.preview.animating() || app.playback.now().is_some_and(|p| p.step.is_some())
}

/// While an episode starts, a box pops up in the middle with a running bar, so enter
/// visibly did something at once. It goes when mpv shows the episode.
fn starting(app: &App, f: &mut Frame) {
    let Some((p, step)) = app.playback.now().and_then(|p| Some((p, p.step?))) else {
        return;
    };
    let color = cover_color(p.color.as_deref());
    // grows out of the middle, fast at first
    let t = (p.since.elapsed().as_millis() as f32 / POP_MS as f32).min(1.0);
    let grow = 1.0 - (1.0 - t).powi(3);
    let (w, h) = (f.area().width.min(56) as f32, f.area().height.min(7) as f32);
    let area = f.area().centered(
        Constraint::Length((w * (0.5 + 0.5 * grow)) as u16),
        Constraint::Length((h * (0.4 + 0.6 * grow)).max(3.0) as u16),
    );
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(color)
        .title(Span::styled(" ▶ Starting ", Style::new().bold()));
    let inner = block.inner(area).inner(Margin::new(2, 1));
    // a light band runs over the bar, like over the loading lists
    let band = (app.started.elapsed().as_millis() / 20) as usize % (inner.width as usize + 10);
    let inner_w = inner.width as usize;
    let lit = |x: usize| (x + 5).abs_diff(band) < 5;
    let bar = (0..inner_w).map(|x| Span::styled("━", if lit(x) { color } else { LINE }));
    let lines = vec![
        Line::from(fit(p.title.clone(), inner_w)).bold(),
        Line::from(vec![
            Span::styled(format!("{} ", spinner(app)), color),
            Span::styled(fit(format!("{step}…"), inner_w.saturating_sub(2)), SOFT),
        ]),
        bar.collect(),
    ];
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    f.render_widget(Paragraph::new(lines), inner);
}

/// The start-up sweep plays, until its time is up or a key shows someone's already going.
fn booting(app: &App) -> bool {
    !app.pressed && app.started.elapsed().as_millis() < BOOT_MS
}

/// How far a left-to-right front with a `band`-wide tail has passed `x`, at progress `t`.
pub fn swept(t: f32, x: u16, width: u16, band: f32) -> f32 {
    t * (width as f32 + band) - x as f32
}

/// Start-up: every glyph runs ░▒▓█ behind a sweeping front, then turns into the real UI.
/// Image cells stay untouched: the Kitty image travels inside them and is sent only once.
fn boot(app: &App, buf: &mut Buffer) {
    if !booting(app) {
        return;
    }
    let t = app.started.elapsed().as_millis() as f32 / BOOT_MS as f32;
    let area = buf.area;
    for (x, y) in area.positions().map(|p| (p.x, p.y)) {
        let cell = &mut buf[(x, y)];
        let d = swept(t, x, area.width, 25.0);
        if d < 25.0 && cell.symbol() != " " && !cell.symbol().contains('\u{10EEEE}') {
            cell.set_symbol(SHADES[(d.max(0.0) / 25.0 * 4.0) as usize]);
        }
    }
}

/// The logo, under a blank row: it's the heaviest thing on the screen, so it gets more room
/// than the panel's inset gives text.
fn logo() -> impl Iterator<Item = Line<'static>> {
    let logo = LOGO.iter().map(|l| Line::from(*l).fg(ACCENT).bold());
    std::iter::once(Line::default()).chain(logo)
}

/// Short name for the breadcrumbs; questions are shown in full in the menu.
fn crumb(s: &crate::Screen) -> &str {
    match s.view {
        View::Confirm(_) => "Confirm",
        _ => &s.title,
    }
}

fn panel() -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(LINE)
}

fn spinner(app: &App) -> &'static str {
    SPINNER[(app.started.elapsed().as_millis() / 80) as usize % SPINNER.len()]
}

fn header(app: &App, f: &mut Frame, area: Rect) {
    let user = match &app.user {
        Some((_, name)) => Line::from(vec![
            Span::styled("● ", Color::Green),
            Span::raw(name.as_str()),
            "  ".into(),
        ]),
        None => Line::from(Span::styled("○ not logged in to AniList  ", SOFT)),
    };
    let [crumbs_area, user_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(user.width() as u16)])
            .spacing(1)
            .areas(area);
    // newest crumbs first; whatever doesn't fit folds into "…", and the current one is cut
    // in the middle, keeping a season's or part's name
    let crumbs: Vec<&str> = app.stack.iter().skip(1).rev().map(crumb).collect();
    let mut room = (crumbs_area.width as usize).saturating_sub(12);
    let mut shown: Vec<String> = Vec::new();
    for (i, t) in crumbs.iter().enumerate() {
        // room for " › …" while older ones follow
        let fold = if i + 1 < crumbs.len() { 4 } else { 0 };
        let t = match i {
            0 => fit_middle(t, room.saturating_sub(3 + fold)),
            _ if width(t) + 3 + fold > room => {
                shown.push("…".into());
                break;
            }
            _ => t.to_string(),
        };
        room = room.saturating_sub(width(&t) + 3);
        shown.push(t);
    }
    // half blocks start its fill on the border's line, which runs through the middle of a
    // column, and its name where the prompt starts
    let mut crumbs = vec![
        Span::styled("▐", ACCENT),
        Span::styled(" ani-hop ", Style::new().fg(Color::Black).bg(ACCENT).bold()),
        Span::styled("▌", ACCENT),
    ];
    let badge = Line::from(crumbs.clone()).width();
    for t in shown.into_iter().rev() {
        crumbs.push(Span::styled(" › ", LINE));
        crumbs.push(Span::raw(t));
    }
    // the name whole or not at all
    if crumbs_area.width as usize >= badge {
        f.render_widget(Line::from(crumbs), crumbs_area);
    }
    f.render_widget(user, user_area);
}

/// What's installed, with an arrow and, in brackets, what's out where there's an update. With
/// less `room` the words "is out" go first, then ani-cli, then the name, then what's out, and
/// then the number.
fn versions(app: &App, room: usize) -> Line<'static> {
    let part = |text: &str, new: Option<&str>, word: &str| {
        let mut spans = vec![Span::styled(text.to_string(), SOFT)];
        if let Some(new) = new {
            spans.push(Span::styled(" ↑", ACCENT));
            spans.push(Span::styled(format!(" ({new}{word})"), SOFT));
        }
        spans
    };
    let own_new = app.release.as_ref().map(|r| r.0.as_str());
    let number = env!("CARGO_PKG_VERSION");
    let (named, alone) = (format!(" ani-hop {number}"), format!(" {number}"));
    let ani_cli_new = app.ani_cli_newer.as_deref();
    let ani_cli = app.ani_cli.as_ref().map(|v| format!("ani-cli {v}"));
    let both = |word: &str| {
        let ani_cli = part(ani_cli.as_ref()?, ani_cli_new, word);
        let dot = Span::styled(" · ", LINE);
        Some([part(&named, own_new, word), vec![dot], ani_cli].concat())
    };
    let widest_first = [
        both(" is out"),
        both(""),
        Some(part(&named, own_new, " is out")),
        Some(part(&alone, own_new, " is out")),
        Some(part(&alone, None, "")),
    ];
    (widest_first.into_iter().flatten().map(Line::from))
        .find(|line| line.width() <= room)
        .unwrap_or_default()
}

/// The question a confirmation asks, and how many answers it has.
fn question(screen: &crate::Screen) -> Option<(&str, usize)> {
    let asks = matches!(screen.view, View::Confirm(_));
    asks.then_some((screen.title.as_str(), screen.menu.items.len()))
}

/// Where a panel's content goes: two columns in from its outer edge, where the top and bottom
/// lines' text starts and ends too, so the whole screen shares its edges.
fn panel_inner(area: Rect) -> Rect {
    panel().inner(area).inner(Margin::new(1, 0))
}

fn question_text(q: &str) -> Paragraph<'_> {
    Paragraph::new(Line::from(q).bold()).wrap(Wrap { trim: true })
}

/// Rows question `q` gets in `inner`: what it wraps to, but leaving the rule under it and
/// its `answers` on screen; and whether that's all of it.
fn question_rows(q: &str, answers: usize, inner: Rect) -> (u16, bool) {
    let q = question_text(q);
    let need = q.line_count(inner.width) as u16;
    let room = inner.height.saturating_sub(1 + answers as u16).max(1);
    (need.clamp(1, room), need <= room)
}

/// Whether a question too long beside the preview may take its place: not one whose preview
/// lists what it acts on (the files Delete takes, the downloads Resume picks up).
fn widens(view: &View) -> bool {
    !matches!(
        view,
        View::Confirm(Pending::Delete(_) | Pending::Resume(..))
    )
}

/// The menu's side of `body`, and the preview's: a question too long for its side takes the
/// whole width, so what it changes reads in full before it's answered.
fn split(body: Rect, asked: Option<(&str, usize)>) -> (Rect, Option<Rect>) {
    let [left, _] =
        Layout::horizontal([Constraint::Percentage(42), Constraint::Fill(1)]).areas(body);
    let menu = Constraint::Length(left.width.min(MENU_MAX));
    let [left, right] = Layout::horizontal([menu, Constraint::Fill(1)]).areas(body);
    match asked {
        Some((q, answers)) if !question_rows(q, answers, panel_inner(left)).1 => (body, None),
        _ => (left, Some(right)),
    }
}

fn menu(app: &mut App, f: &mut Frame, area: Rect) {
    let spin = spinner(app);
    let shimmer = (app.started.elapsed().as_millis() / 30) as usize;
    // what "Continue with" on a show's page plays
    let mut next = None;
    let mut unaired = false;
    // the episode downloading right now on its row, or how far it got when paused
    let mut dl_row = None;
    match &app.screen().view {
        View::Show(m) => next = Some(app.progress(m).next().to_string()),
        View::Episodes(m, _) => (unaired, dl_row) = (app.upcoming(m), app.show_downloads(m).row()),
        _ => {}
    }
    let screen = app.stack.last_mut().unwrap();
    let block = panel();
    let inner = panel_inner(area);
    f.render_widget(block, area);
    // a confirmation shows its question where the filter prompt would be, wrapped
    let asked = question(screen);
    let rows = asked.map_or(1, |(q, answers)| question_rows(q, answers, inner).0);
    let question = asked.map(|(q, _)| q);
    let [prompt_area, info_area, list_area] = Layout::vertical([
        Constraint::Length(rows),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);

    // what's typed starts where the rows' labels do, with a column free for the cursor
    let room = (prompt_area.width as usize).saturating_sub(4);
    let (before, after) = screen.menu.prompt(room);
    let mut prompt = Line::from(vec!["❯  ".fg(ACCENT).bold(), Span::raw(before)]);
    let cursor_x =
        (prompt_area.x + prompt.width() as u16).min(prompt_area.right().saturating_sub(1));
    prompt.push_span(Span::raw(after));
    // what typing does on this screen, where it's going to appear, and whole or not at all
    let hint = match &screen.view {
        View::Input(Input::Search) => "type to search AniList",
        View::Input(Input::ClientId) => "paste your client ID",
        View::Input(Input::Token) => "paste the token",
        // these start with their text, and their help says what empty does
        View::Input(_) => "",
        _ if screen.menu.items.is_empty() => "",
        _ => "type to filter",
    };
    if screen.menu.query.is_empty() && width(hint) <= room {
        prompt.push_span(Span::styled(hint, SOFT));
    }
    match question {
        Some(q) => f.render_widget(question_text(q), prompt_area),
        None => {
            f.render_widget(prompt, prompt_area);
            // none until there's text to be in
            if !screen.menu.query.is_empty() {
                f.set_cursor_position((cursor_x, prompt_area.y));
            }
        }
    }

    // an input as a fixed menu: its rule alone. The top line and the help say what it asks
    // for. The help is in the preview's wider column, so an address fits on one row, unless
    // that has the show a source is searched for
    if let View::Input(input) = &screen.view {
        let rule = "─".repeat(info_area.width as usize);
        f.render_widget(Line::styled(rule, LINE), info_area);
        if matches!(input, Input::SourceQuery(_)) {
            let [_, help_area] =
                Layout::horizontal([Constraint::Length(3), Constraint::Fill(1)]).areas(list_area);
            f.render_widget(
                Paragraph::new(input_help(input)).wrap(Wrap { trim: false }),
                help_area,
            );
        }
        return;
    }

    let m = &screen.menu;
    // how many there are, and while filtering how many of them match
    let picks = |i: &usize| !m.items[*i].action;
    let all = (0..m.items.len()).filter(picks).count();
    let varies = matches!(
        screen.view,
        View::Shows(..) | View::Episodes(..) | View::Sources(..)
    );
    let count = match m.query.is_empty() {
        true if !varies => String::new(), // a fixed menu: its rule alone
        true => all.to_string(),
        false => format!(
            "{}/{all}",
            m.matches.iter().filter(|(i, _)| picks(i)).count()
        ),
    };
    let first_load = screen.loading() && m.items.is_empty();
    let count = if first_load { String::new() } else { count };
    // where the count comes, while there's none yet
    let gap = if count.is_empty() { "" } else { " " };
    let mut info = vec![Span::styled(count, SOFT)];
    if screen.loading() {
        info.push(Span::styled(format!("{gap}{spin}"), ACCENT));
    }
    if first_load {
        f.render_widget(skeleton(list_area, shimmer), list_area);
    }
    if !m.marked.is_empty() {
        info.push(Span::styled(
            format!(" ({} marked)", m.marked.len()),
            Color::Green,
        ));
    }
    let used: usize = info.iter().map(|s| s.width()).sum();
    // a gap only after something: a fixed menu's rule starts where its rows do
    let gap = if used > 0 { " " } else { "" };
    let line = "─".repeat((info_area.width as usize).saturating_sub(used + gap.len()));
    info.push(Span::styled(format!("{gap}{line}"), LINE));
    f.render_widget(Line::from(info), info_area);
    // an empty list says so, instead of a bare 0
    let empty = match &screen.view {
        _ if !m.items.is_empty() && m.matches.is_empty() => Some("Nothing matches the filter"),
        _ if !m.items.is_empty() || screen.loading() => None,
        View::Shows(list) if list.is_local() => Some("Nothing downloaded yet"),
        View::Shows(list) if list.is_search() => Some("No shows found"),
        View::Shows(..) => Some("Nothing on this list"),
        View::Episodes(..) if unaired => Some("Not out yet"),
        View::Episodes(..) => Some("No episodes found"),
        // its download row goes when none of its shows is out
        View::Bulk(_) => Some("None of these shows is out yet"),
        View::Sources(..) => Some("No sources found"),
        _ => None,
    };
    if let Some(text) = empty {
        let line = Line::from(vec!["   ".into(), Span::styled(text, SOFT)]);
        return f.render_widget(line, list_area);
    }

    // the episode or trailer being started shows it right where enter was pressed
    let busy = app.playback.now().and_then(|p| {
        let key = match (&screen.view, &p.kind) {
            (View::Episodes(m, EpMode::Play), AttemptKind::Episode(ep)) if m.id == p.id => {
                ep.clone()
            }
            (View::Show(m), AttemptKind::Trailer) if m.id == p.id => ShowRow::Trailer.key().into(),
            (View::Show(m), AttemptKind::Episode(ep))
                if m.id == p.id && next.as_ref() == Some(ep) =>
            {
                ShowRow::Next.key().into()
            }
            _ => return None,
        };
        Some((
            key,
            p.step.map_or("playing".into(), |s| format!("{spin} {s}…")),
        ))
    });
    // and the next page right on "More…"
    let fetching = matches!(&screen.view, View::Shows(list) if list.fetching());
    let busy = busy.or_else(|| fetching.then(|| ("more".to_string(), format!("{spin} loading…"))));
    let busy = busy.or(dl_row);
    let columns = list_area.width.saturating_sub(1).max(2) as usize; // minus the pointer column
    let titles = matches!(
        screen.view,
        View::Shows(..) | View::Sources(..) | View::Main
    );
    let selected = m.state.selected();
    // before anything is in it, it stays scrolled to where it was
    if m.matches.is_empty() || list_area.is_empty() {
        return;
    }
    let (first, mut near) = near_view(&m.state, m.matches.len(), list_area.height as usize);
    let rows: Vec<ListItem> = (m.matches.iter().enumerate())
        .skip(first)
        .take(list_area.height as usize * 2)
        .map(|(k, (i, hits))| {
            let item = &m.items[*i];
            let mark = match (m.marked.contains(i), item.done) {
                (true, _) => "●",
                (false, true) => "✓",
                _ => " ",
            };
            let mut spans = vec![Span::styled(mark, Color::Green), " ".into()];
            // on the main menu what it's for stands out, and what leaves it steps back
            let main = matches!(screen.view, View::Main);
            let hero = main && item.key.starts_with("continue:");
            let plain = match item.done || main && item.key == "quit" {
                true => SOFT,
                false => Style::new(),
            };
            let busy_row = busy.as_ref().filter(|(k, _)| *k == item.key);
            let rating = item.rating.filter(|_| busy_row.is_none());
            let rating_text = rating.map(crate::anilist::rating_text);
            // a title makes room for what's short and always worth seeing (a show's progress),
            // unless too little of the title would be left to tell which show it is
            let short = match width(&item.short) {
                0 => 0,
                w => w + 1,
            };
            let room = titles.then(|| match (columns - 2).saturating_sub(short) {
                r if r >= 20 => r,
                _ => columns - 2,
            });
            spans.extend(row_label(&item.label, hits, plain, room));
            // only under the cursor: elsewhere it would pass for one
            if let Some(play) = spans.get_mut(2).filter(|_| hero && selected == Some(k)) {
                play.style = ACCENT.into();
            }
            let mut used: usize = spans.iter().map(|s| s.width()).sum();
            // a watched episode trims its title at the end to keep room for its rating, unless
            // too little would stay to read which episode it is
            let label_max = match &rating_text {
                Some(rt) if (columns - 2).saturating_sub(rt.len() + 1) >= 20 => {
                    columns - rt.len() - 1
                }
                _ => columns,
            };
            // a title too long for the row ends in "…", like a cut hint
            if used > label_max {
                while used >= label_max
                    && let Some(s) = spans.pop()
                {
                    used -= s.width();
                }
                spans.push(Span::styled("…", plain));
                used += 1;
            }
            let room = columns.saturating_sub(used + 1);
            let mut right = Vec::new();
            if let (Some(r), Some(rt)) = (rating, rating_text) {
                if !item.hint.is_empty() && width(&item.hint) + 3 + rt.len() <= room {
                    right.push(Span::styled(item.hint.clone(), SOFT));
                    right.push(Span::styled(" · ", LINE));
                }
                right.push(Span::styled(rt, rating_style(r)));
            } else {
                let (mut hint, style): (_, Style) = match busy_row {
                    Some((_, text)) => (text.clone(), ACCENT.into()),
                    _ if hero => (item.hint.clone(), ACCENT.into()),
                    // what Settings is there to show
                    _ if matches!(screen.view, View::Settings | View::Playback(_)) => {
                        (item.hint.clone(), Style::new())
                    }
                    _ => (item.hint.clone(), SOFT),
                };
                if width(&hint) > room && !item.short.is_empty() {
                    hint = item.short.clone();
                }
                let hint = drop_parts(hint, room);
                // a hint cut to less than half says nothing ("not l…", "loses pr…"), so it goes
                let w = width(&hint);
                if !hint.is_empty() && (w <= room || room > 3 && room * 2 >= w) {
                    right.push(Span::styled(fit(hint, room), style));
                }
            }
            let taken: usize = right.iter().map(|s| s.width()).sum();
            if taken > 0 && taken <= room {
                spans.push(" ".repeat(columns.saturating_sub(used + taken)).into());
                spans.extend(right);
            }
            // its row only, not a rule under it, and what's gray reads in full there
            if selected == Some(k) {
                for s in &mut spans {
                    if s.style.fg == SOFT.fg {
                        s.style.fg = None;
                    }
                    s.style = s.style.patch(SELECTED);
                }
            }
            let mut lines = vec![Line::from(spans)];
            // under the row, so the cursor stays on the episode
            if let Some((next, _)) = m.matches.get(k + 1)
                && m.items[*next].group != item.group
            {
                lines.push(rule(&m.items[*next].group, columns));
            }
            ListItem::new(lines)
        })
        .collect();
    let list = List::new(rows)
        .highlight_symbol(Line::styled("▌", ACCENT))
        .highlight_spacing(HighlightSpacing::Always);
    f.render_stateful_widget(list, list_area, &mut near);
    *screen.menu.state.offset_mut() = first + near.offset();
}

/// Where a list of `len` rows can start in `height` lines, and its state counted from there, so
/// only the rows near the view are built: a big list has thousands, and every key redraws it.
/// How far it scrolls is still ratatui's to say, as a row with a rule under it takes two lines.
/// It ends with the cursor in view, so it starts at most `height` rows before it and
/// `height * 2` rows are always enough.
fn near_view(state: &ListState, len: usize, height: usize) -> (usize, ListState) {
    let last = len.saturating_sub(1);
    let offset = state.offset().min(last);
    let selected = state.selected().map(|s| s.min(last));
    let first = selected.map_or(offset, |s| {
        offset.max((s + 1).saturating_sub(height)).min(s)
    });
    let near = ListState::default().with_selected(selected.map(|s| s - first));
    (first, near)
}

/// `s` without its last " · " parts, as many as it takes to fit `room` columns.
fn drop_parts(mut s: String, room: usize) -> String {
    while width(&s) > room
        && let Some(at) = s.rfind(" · ")
    {
        s.truncate(at);
    }
    s
}

/// A faint line where a list's next group starts, with its name if it has one.
fn rule(name: &str, columns: usize) -> Line<'static> {
    // in line with the labels, past the check column
    let (lead, name) = match name {
        "" => ("  ", String::new()),
        _ => (
            "  ── ",
            format!("{} ", fit(name.to_string(), columns.saturating_sub(8))),
        ),
    };
    let rest = columns.saturating_sub(width(lead) + width(&name));
    Line::from(vec![
        Span::styled(lead, LINE),
        Span::styled(name, SOFT),
        Span::styled("─".repeat(rest), LINE),
    ])
}

/// Placeholder rows with a light band running over them while the first fetch is out.
fn skeleton(area: Rect, tick: usize) -> Text<'static> {
    let band = tick % (area.width as usize + 30);
    (0..area.height.min(14) as usize)
        .map(|row| {
            let len = 14 + (row * 7919 % 23); // stable pseudo-random widths
            let spans: Vec<Span> = (0..len)
                .map(|x| {
                    let lit = (x + 3 + row).abs_diff(band) < 4;
                    Span::styled("━", if lit { Color::Gray } else { LINE })
                })
                .collect();
            Line::from([vec!["   ".into()], spans].concat())
        })
        .collect::<Vec<_>>()
        .into()
}

fn input_help(input: &Input) -> Vec<Line<'static>> {
    match input {
        // AniList takes the text as it is; fzf's syntax is for the list it finds
        Input::Search => {
            let row = |typed: &'static str, does: &'static str| {
                Line::from(vec![
                    Span::styled(format!("{typed:<11}"), ACCENT),
                    does.into(),
                ])
            };
            vec![
                "A show's English or Japanese name, or a nickname like aot.".into(),
                "".into(),
                "Then filter the list:".into(),
                row("'titan", "exact match"),
                row("^attack", "starts with"),
                row("titan$", "ends with"),
                row("!season", "leaves out"),
                row("fri | aot", "either one"),
            ]
        }
        // one line per step or idea, wrapped by the pane, as 80 columns leave it 42
        Input::ClientId => vec![
            "One-time setup: ani-hop needs your own AniList API client.".into(),
            "".into(),
            "1. On anilist.co/settings/developer, choose Create New Client.".into(),
            "2. Name it ani-hop, with this redirect URL:".into(),
            Line::styled(PIN_REDIRECT, ACCENT),
            "3. Paste its client ID at ❯ and press enter.".into(),
        ],
        Input::Token => vec![
            "Approve ani-hop in your browser, then paste the token AniList shows and press enter."
                .into(),
            "".into(),
            Line::styled(
                "Pasting the whole redirect URL works too.",
                Style::new().italic(),
            ),
            "".into(),
            "Wrong client ID? Leave ❯ empty and press enter to change it.".into(),
        ],
        Input::SourceQuery(_) => vec![
            "Search ani-cli with this text, then pick the right source. ani-hop keeps it.".into(),
        ],
        Input::DownloadDir => vec![
            "Downloads go in the folder at ❯. ~ works.".into(),
            format!("Empty resets to {}.", ani::tilde(&ani::default_root())).into(),
            "".into(),
            "Shows downloaded before keep their folder, also for new episodes.".into(),
        ],
    }
}

fn preview(app: &mut App, f: &mut Frame, area: Rect) {
    let inner = panel_inner(area);
    f.render_widget(panel(), area);
    let screen = app.stack.last().unwrap();
    let media = match &screen.view {
        View::Shows(list) => (screen.menu.current())
            .and_then(|it| list.show(&it.key))
            .cloned(),
        View::Show(m)
        | View::Episodes(m, _)
        | View::DlChoice(m, _)
        | View::Status(m)
        | View::Sources(m, ..)
        | View::Input(Input::SourceQuery(m))
        | View::Audio(Some(m))
        | View::Playback(m)
        | View::Confirm(Pending::Remove(m) | Pending::Stop(m, _) | Pending::Pause(m, _)) => {
            Some(m.clone())
        }
        View::Confirm(Pending::Progress(marks, _)) => marks.first().map(|k| k.entry.clone()),
        View::Main => (screen.menu.current())
            .and_then(|it| app.on_continue_row(&it.key))
            .cloned(),
        _ => None,
    };
    // posters just below the cursor load ahead, so scrolling shows them instantly
    let ahead: Vec<Media> = match &screen.view {
        View::Shows(list) => {
            let cur = screen.menu.state.selected().unwrap_or(0);
            let below = screen.menu.matches.iter().skip(cur + 1).take(6);
            below
                .filter_map(|(i, _)| list.shows.get(*i).cloned())
                .collect()
        }
        // and the sequels an episode list runs on into, whose posters its episodes show
        View::Episodes(m, _) => app.parts(m).iter().map(|(_, p)| p.clone()).collect(),
        _ => Vec::new(),
    };
    let ep = match &screen.view {
        // a row that's no episode shows the show
        View::Episodes(..) => (screen.menu.current())
            .filter(|it| !it.action)
            .map(|it| it.key.clone()),
        // the one the Continue row plays
        View::Main => (media.as_ref())
            .and_then(|m| app.progress(m).next_out())
            .map(|ep| ep.to_string()),
        _ => None,
    };
    app.preview.read(media.as_ref().map(|m| (m.id, ep.clone())));
    if let Some(m) = media {
        let page = preview::page(&Shown {
            show: &m,
            ep: ep.as_deref(),
            progress: app.progress(&m),
            entries: &app.entries,
            source: app.sources.get(m.id),
            on_disk: app.local.get(&m.id).map_or(0, |s| s.eps.len()),
            info: ep.as_deref().and_then(|ep| app.ep_about(&m, ep)),
            unwatched_ratings: ep.is_some()
                && !matches!(screen.view, View::Main)
                && app.prefs.toggle(crate::prefs::Toggle::Ratings, Some(m.id)),
            next: matches!(screen.view, View::Main),
        });
        return app.preview.draw(&page, &ahead, f, area, inner);
    }
    let lines: Vec<Line> = match &screen.view {
        View::Bulk(list) => list
            .iter()
            .map(|m| {
                let mut line = Line::from(format!("• {}", m.name()));
                if app.upcoming(m) {
                    line.push_span(Span::styled(" · not out yet", SOFT));
                }
                line
            })
            .collect(),
        // a show's files under its folder, already scanned in the background so drawing never
        // touches a sleeping disk
        View::Confirm(Pending::Delete(targets)) => (targets.iter())
            .flat_map(|target| {
                let (root, files) = match target {
                    DeleteTarget::Episode(p) => (p, &[][..]),
                    DeleteTarget::Show(dir, files) => (dir, &files[..]),
                };
                let head = Line::from(format!("✗ {}", ani::name(root)));
                let files = files.iter();
                let files = files.map(|f| Line::styled(format!("    {}", ani::name(f)), SOFT));
                std::iter::once(head).chain(files)
            })
            .collect(),
        View::Confirm(Pending::Resume(jobs, _)) => jobs
            .iter()
            .map(|j| {
                let eps = match j.eps.as_deref() {
                    Some([one]) => format!("episode {one}"),
                    Some(e @ [first, .., last]) => format!("{} episodes ({first}–{last})", e.len()),
                    _ => "unwatched episodes".into(),
                };
                Line::from(format!("↓ {} · {eps}", j.media.name()))
            })
            .collect(),
        View::Setup => setup(app),
        View::Settings => settings_help(app),
        _ => banner(app, inner),
    };
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn setup(app: &App) -> Vec<Line<'static>> {
    let mark = |good: bool| match good {
        true => Span::styled("  ✓ ", Color::Green),
        false => Span::styled("  ✗ ", Color::Red),
    };
    let row = |good: bool, name: &str, what: &'static str| {
        // an extra: without it ani-hop works, just plainer
        let mark = match good || name != "graphics" {
            true => mark(good),
            false => Span::styled("  ○ ", Color::Yellow),
        };
        Line::from(vec![
            mark,
            format!("{name:<10}").into(),
            Span::styled(what, SOFT),
        ])
    };
    // enter on Install or Update runs this, which the hint shows cut short
    let command =
        |cmd: String| Line::from(vec![Span::styled("❯ ", ACCENT), Span::styled(cmd, SOFT)]);
    let mut v: Vec<Line> = logo().collect();
    // what to do first: a long checklist must not push it out of a small terminal
    let pkgs: Vec<&str> = app.missing.iter().map(|d| d.1).collect();
    if let Some(cmd) = ani::install_command(&pkgs).filter(|_| !pkgs.is_empty()) {
        v.extend(["".into(), command(cmd)]);
    } else if !pkgs.is_empty() {
        // shortcut: worded for Homebrew, the only way to land here on Linux or macOS; word
        // it per OS if another one is added
        let names: Vec<&str> = app.missing.iter().map(|d| d.0).collect();
        let brew: Vec<&str> = (names.iter().copied())
            .filter(|n| *n != "xdg-open")
            .collect();
        v.push("".into());
        if !brew.is_empty() {
            let text = format!("Install with Homebrew (brew.sh): {}", brew.join(" "));
            v.push(Line::styled(text, Color::Yellow));
        }
        if names.contains(&"xdg-open") {
            // only on Linux (deps() leaves it out on macOS), and Homebrew has no xdg-utils
            v.push(Line::styled("xdg-open: xdg-utils from your distro", SOFT));
        }
    }
    v.extend(["".into(), Line::from("Tools").bold()]);
    for (bin, _, what) in ani::deps() {
        v.push(row(!app.missing.iter().any(|d| d.0 == bin), bin, what));
    }
    v.push(row(
        kitty::supported(),
        "graphics",
        "posters in Ghostty or kitty",
    ));
    v.extend(["".into(), Line::from("AniList").bold()]);
    match &app.user {
        Some((_, name)) => v.push(Line::from(vec![
            mark(true),
            format!("logged in as {name}").into(),
        ])),
        None => v.extend([
            Line::styled("  Log in to see your lists", SOFT),
            Line::styled("  and save progress after each episode.", SOFT),
        ]),
    }
    v
}

/// That a newer ani-hop is out, if one is.
fn update_notice(app: &App) -> Vec<Line<'static>> {
    let notice = |(new, cmd): &(String, String)| {
        Line::styled(format!("↑ ani-hop {new} is out: {cmd}"), ACCENT)
    };
    app.release.iter().map(notice).collect()
}

/// What Settings says under a setting that shows can have their own choice of.
const PER_SHOW: &str = "Each show can override this under Playback…";

/// Right-hand explanation for the focused row on Settings & AniList.
fn settings_help(app: &App) -> Vec<Line<'static>> {
    let mut v = update_notice(app);
    if !v.is_empty() {
        v.push("".into());
    }
    let key = app.screen().menu.current().map_or("", |i| &i.key);
    let (title, body, note) = match key {
        "skip" => (
            "Skip openings and endings",
            "Jumps over openings and endings in mpv. A show's last episode keeps its ending.",
            PER_SHOW,
        ),
        "autoplay" => (
            "Autoplay next episode",
            "When an episode plays to the end, marks it watched on AniList without asking and starts the next one.",
            PER_SHOW,
        ),
        "preload" => (
            "Preload next episode",
            "Fetches the next episode's stream while a show's page is open, so playback starts right away.",
            "Uses a little more data if you don't play it.",
        ),
        "ratings" => (
            "Unwatched episode ratings",
            "Shows AniDB episode ratings before you've watched them. Watched episodes always show their rating.",
            "Off by default to avoid spoilers. Each show can override this under Playback…",
        ),
        "audio" => (
            "Default audio",
            "Language and subtitles for streams and downloads. Falls back to subtitles if a dub isn't out yet.",
            PER_SHOW,
        ),
        "folder" => (
            "Download folder",
            "Where new show folders are saved. Shows downloaded elsewhere stay where they are.",
            "Leave it empty to go back to the default.",
        ),
        "login" | "logout" => (
            "AniList",
            "Syncs your lists and episode progress across devices, and powers the Continue row on the main menu.",
            "",
        ),
        _ => return banner(app, Rect::default()),
    };
    v.push(Line::from(title).bold());
    v.push("".into());
    v.push(body.into());
    if !note.is_empty() {
        v.push("".into());
        v.push(Line::styled(note, SOFT));
    }
    v
}

/// The start panel in `area`: the logo only where everything else fits under it, as a short
/// screen keeps an update notice (two or three rows at 80 columns) and every key instead.
fn banner(app: &App, area: Rect) -> Vec<Line<'static>> {
    // a key, what it does, and the other keys that do the same
    let key = |k: &'static str, what: &'static str, also: &'static str| {
        // padded only beside other keys: trailing spaces would wrap in a narrow preview
        let (what, also) = match also {
            "" => (what.to_string(), String::new()),
            _ => (format!("{what:<21}"), format!("{also:>8}")),
        };
        Line::from(vec![
            Span::styled(format!("{k:>4}  "), ACCENT),
            Span::raw(what),
            Span::styled(also, SOFT),
        ])
    };
    let mut v = update_notice(app);
    let top = app.screen();
    if let View::Input(input) = &top.view {
        if !v.is_empty() {
            v.push("".into());
        }
        v.extend(input_help(input));
    }
    // on an input typing is the text itself; on an empty list only esc and ^c do something.
    // Only what nothing else says: the footer and the preview's border name the other keys
    // where they work
    if !matches!(top.view, View::Input(_)) && !top.menu.items.is_empty() {
        // the arrows lead, as esc clears a filter before it goes back
        if !v.is_empty() {
            v.push("".into());
        }
        // ^k deletes what's after the cursor
        let also = match top.menu.text_after_cursor() {
            true => "^j",
            false => "^k ^j",
        };
        v.push(key("↑ ↓", "move", also));
        // while there's text they edit it
        v.extend(match top.menu.typed() {
            true => [key("← →", "move in the text", ""), key("^l", "select", "")],
            false => [key("→", "select", "^l"), key("←", "back", "^h")],
        });
        v.extend([
            "".into(),
            key("type", "filter the list", ""),
            // 35 columns, of the 42 that 80 leave the preview
            Line::styled(format!("{:6}'exact ^start end$ !not a | b", ""), SOFT),
            key("esc", "clear the filter, then back", ""),
        ]);
    }
    let below = Paragraph::new(v.clone()).wrap(Wrap { trim: false });
    let logo_h = LOGO.len() + 2; // and the blank lines around it
    if below.line_count(area.width) + logo_h <= area.height as usize {
        v.splice(0..0, logo().chain(["".into()]));
    }
    v
}

fn footer(app: &App, f: &mut Frame, area: Rect) {
    // what it says starts where the prompt does: a column in, and one from each text below
    let area = Rect {
        x: area.x + 1,
        width: area.width.saturating_sub(1),
        ..area
    };
    let screen = app.screen();
    let columns = area.width as usize;
    let enter = app.enter_verb();
    let filtered = !screen.menu.query.is_empty();
    // not while a filter hides every row: there's nothing to mark
    let marks = screen.menu.multi && !screen.menu.matches.is_empty();
    let more = matches!(&screen.view, View::Shows(list) if list.more_page().is_some());
    let episodes = matches!(&screen.view, View::Episodes(_, EpMode::Play));
    let keys = [
        (marks, "tab", "mark"),
        (marks, "^t", "all"),
        (more && enter.is_some(), "^f", "more"),
        // none when enter does nothing (episodes another ani-hop has queued)
        (enter.is_some(), "enter", enter.unwrap_or("")),
        // only where catt is: few have a Chromecast to cast to
        (app.catt && episodes && enter.is_some(), "^o", "cast"),
        // esc empties a typed filter (or a prefilled input) before it goes back, and the main
        // menu has nothing to go back to
        (filtered, "esc", "clear"),
        (!filtered && app.stack.len() > 1, "esc", "back"),
        (more && enter.is_none(), "^f", "more"),
        (true, "^c", "quit"),
    ];
    let shown = keys.into_iter().filter(|k| k.0);
    let hints: Line = shown
        .flat_map(|(_, k, what)| {
            [
                Span::styled(k, ACCENT),
                Span::styled(format!(" {what}  "), SOFT),
            ]
        })
        .collect();
    // what went wrong stays until a key: it may have happened while the player had the screen
    let toast = (app.toast.as_ref()).filter(|t| t.1 || t.2.elapsed().as_secs() < 4);
    // read once: the worker can take the last one off between two reads
    let dl = app.downloads.snapshot();
    let n = dl.pending;
    let status = match (toast, app.playback.now()) {
        // shortcut: what's still underway is told apart by its "…"; give toasts a kind once a
        // finished one can end in "…"
        (Some((text, err, _)), _) => Line::styled(
            fit(format!(" {text}"), columns.saturating_sub(2)),
            match (*err, text.ends_with('…')) {
                (true, _) => Color::Red,
                (false, true) => ACCENT,
                _ => Color::Green,
            },
        ),
        // while it starts the pop-up says so, and downloads keep their line
        (_, Some(p)) if p.step.is_none() => {
            Line::from(vec![Span::styled(" ▶ ", ACCENT), p.title.as_str().into()])
        }
        _ if n > 0 => {
            // how far the one downloading got first, so that's what 80 columns keep, then
            // which one it is and what's after it
            let head = match (&dl.now, dl.paused) {
                (Some(d), true) => crate::show_downloads::paused(d),
                (Some(d), false) => format!("{} ↓ {}", spinner(app), d.text),
                (None, true) => format!("‖ paused · {n} queued"),
                (None, false) => format!("{} ↓ {n} queued", spinner(app)),
            };
            let head = format!(" {head} ");
            let tail = (dl.now.as_ref()).map_or(String::new(), |d| match n - 1 {
                0 => format!("· {}", d.label),
                more => format!("· {} · {more} more queued", d.label),
            });
            // cut before the key hints, with a column between
            let room = columns.saturating_sub(hints.width() + width(&head) + 1);
            let tail = match room >= 4 {
                true => fit(drop_parts(tail, room), room),
                false => String::new(),
            };
            Line::from(vec![Span::styled(head, ACCENT), Span::styled(tail, SOFT)])
        }
        // only with nothing else to say, and only on the main menu
        _ if app.stack.len() == 1 => versions(app, columns.saturating_sub(hints.width() + 1)),
        _ => Line::default(),
    };
    // a toast that doesn't fit beside the hints gets their place until it fades, up to the edge
    // they end at
    let crowded = toast.is_some() && status.width() + hints.width() + 1 > columns;
    let hints_width = if crowded { 1 } else { hints.width() as u16 };
    // a column between them, so a cut status line doesn't run into the keys
    let [status_area, hints_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(hints_width)])
            .spacing(1)
            .areas(area);
    f.render_widget(status, status_area);
    if !crowded {
        f.render_widget(hints, hints_area);
    }
}

/// A row's label, a span per grapheme as drawn (joined emoji stay whole), with the filter's
/// matches lit (`hits`, by grapheme, as the filter counts them). With `room`, a show's title too long for it
/// keeps its end, as seasons and parts of one show differ there: "Attack on Titan Fi…Special 2".
fn row_label(text: &str, hits: &[u32], plain: Style, room: Option<usize>) -> Vec<Span<'static>> {
    let cut = room.and_then(|room| middle_cut(text, room));
    let mut spans = Vec::new();
    let (mut at, mut i) = (0, 0u32);
    for g in graphemes(text) {
        let style = match hits.binary_search(&i) {
            Ok(_) => Style::new().fg(MATCH).bold(),
            Err(_) => plain,
        };
        let start = at;
        (at, i) = (at + g.len(), i + 1);
        match cut {
            Some((head, tail)) if start >= head && start < tail => {
                if start == head {
                    spans.push(Span::styled("…", plain));
                }
            }
            _ => spans.push(Span::styled(g, style)),
        }
    }
    spans
}

/// Where to cut `label` to fit `room` columns, keeping its start and its last two words (or
/// its last one), where a season or part says which it is: (end of the start, start of the
/// end) as byte offsets. None when it fits, or when that end takes over half the room.
fn middle_cut(label: &str, room: usize) -> Option<(usize, usize)> {
    if width(label) <= room {
        return None;
    }
    let starts: Vec<usize> = label.match_indices(' ').map(|(i, _)| i + 1).collect();
    let ends = [starts.iter().rev().nth(1), starts.last()];
    let tail = *(ends.into_iter().flatten())
        .filter(|&&t| !label[t..].trim().is_empty())
        .find(|&&t| width(&label[t..]) <= room / 2)?;
    let head = leading(label, room - width(&label[tail..]) - 1);
    Some((head.trim_end().len(), tail))
}

/// `label` cut in the middle to fit `room` (`middle_cut`), else at its end.
fn fit_middle(label: &str, room: usize) -> String {
    match middle_cut(label, room) {
        Some((head, tail)) => format!("{}…{}", &label[..head], &label[tail..]),
        None => fit(label.to_string(), room),
    }
}

/// `s` cut to `room` columns with "…", measured as drawn: CJK characters take two.
pub fn fit(s: String, room: usize) -> String {
    if width(&s) <= room {
        return s;
    }
    // and a column for the "…"
    leading(&s, room.saturating_sub(1)) + "…"
}

/// How many columns `s` takes as drawn.
pub fn width(s: &str) -> usize {
    Span::raw(s).width()
}

/// The characters of `s` as drawn: "❤️" is two of Rust's and two columns.
pub fn graphemes(s: &str) -> Vec<String> {
    let span = Span::raw(s);
    let graphemes = span.styled_graphemes(Style::new());
    graphemes.map(|g| g.symbol.to_string()).collect()
}

/// The start of `s` that fits in `room` columns, in whole graphemes.
fn leading(s: &str, mut room: usize) -> String {
    let fits = |g: &String| {
        let left = room.checked_sub(width(g));
        room = left.unwrap_or(0);
        left.is_some()
    };
    graphemes(s).into_iter().take_while(fits).collect()
}

/// A show's cover color (`#rrggbb`), unless it's too dark to see.
pub fn cover_color(color: Option<&str>) -> Color {
    match color.and_then(hex) {
        Some(Color::Rgb(r, g, b)) if r as u16 + g as u16 + b as u16 > 180 => Color::Rgb(r, g, b),
        _ => ACCENT,
    }
}

pub fn hex(s: &str) -> Option<Color> {
    let v = u32::from_str_radix(s.strip_prefix('#')?, 16).ok()?;
    Some(Color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_reads_in_full_before_its_answers() {
        let q = "Mark episode 2 of Attack on Titan Final Season Special 2 as watched? \
                 Unmarks 3–5 and moves it to Watching.";
        // the screen's body: all but the header and the footer
        let body = |w: u16, h: u16| Rect::new(0, 1, w, h - 2);
        // too long beside the preview in a small terminal: it takes the whole width
        let (menu, preview) = split(body(40, 12), Some((q, 2)));
        assert_eq!((menu, preview), (body(40, 12), None));
        assert_eq!(question_rows(q, 2, panel_inner(menu)), (4, true));
        // beside the preview where it fits
        let (menu, preview) = split(body(80, 24), Some((q, 2)));
        assert!(preview.is_some() && question_rows(q, 2, panel_inner(menu)).1);
        assert!(
            split(body(40, 12), None).1.is_some(),
            "other screens keep it"
        );
        // and questions whose preview lists what they act on
        assert!(!widens(&View::Confirm(Pending::Delete(Vec::new()))));
        assert!(widens(&View::Confirm(Pending::Remove(Media::default()))));
    }

    #[test]
    fn rows_near_the_view_draw_as_the_whole_list() {
        const LEN: usize = 60;
        // every third row has a rule under it
        let row = |i: usize| ListItem::new(format!("{i}{}", ["\n──", "", ""][i % 3]));
        for height in 1..12 {
            let area = Rect::new(0, 0, 6, height);
            let (mut whole, mut near) = (ListState::default(), ListState::default());
            // down, up, pages, jumps and the ends, each from where the last one scrolled to
            let mut walk: Vec<_> = (0..LEN).chain((0..LEN).rev()).map(Some).collect();
            walk.extend([9, 18, 27, 59, 50, 41, 0, 59, 0, 30, 31, 29, 58, LEN].map(Some));
            // the last one is past the end, and then there is no cursor
            walk.push(None);
            for s in walk {
                let (mut want, mut got) = (Buffer::empty(area), Buffer::empty(area));
                whole.select(s);
                let list = List::new((0..LEN).map(row)).highlight_symbol(">");
                StatefulWidget::render(list, area, &mut want, &mut whole);

                near.select(s);
                let (first, mut state) = near_view(&near, LEN, height as usize);
                let rows = (first..LEN).take(height as usize * 2).map(row);
                let list = List::new(rows).highlight_symbol(">");
                StatefulWidget::render(list, area, &mut got, &mut state);
                *near.offset_mut() = first + state.offset();
                assert_eq!(got, want, "row {s:?} in {height} lines");
            }
        }
    }

    #[test]
    fn a_rule_names_the_next_group_across_the_row() {
        let text = |l: Line| {
            l.spans
                .iter()
                .map(|s| s.content.to_string())
                .collect::<String>()
        };
        let named = text(super::rule("Season 3 Part 2", 30));
        assert_eq!(named, "  ── Season 3 Part 2 ─────────");
        assert_eq!(named.chars().count(), 30);
        assert_eq!(text(super::rule("", 6)), "  ────");
        let cut = text(super::rule("Attack on Titan Season 3 Part 2", 20));
        assert!(cut.starts_with("  ── Attack on") && cut.contains('…'));
        assert_eq!(cut.chars().count(), 20);
    }

    #[test]
    fn cuts_hints_by_width_not_chars() {
        // ~/ビデオ is the Japanese videos folder: 11 chars, 14 columns
        assert_eq!(fit("~/ビデオ/Anime".into(), 11), "~/ビデオ/A…");
        assert_eq!(fit("~/ビデオ/Anime".into(), 14), "~/ビデオ/Anime");
        assert_eq!(fit("on".into(), 0), "…");
    }

    #[test]
    fn rows_draw_whole_graphemes() {
        let family = "👩\u{200d}👩\u{200d}👧";
        let title = family.repeat(8) + " Final Part 2";
        let spans = row_label(&title, &[], Style::new(), Some(26));
        let text: String = spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(
            text.ends_with("…Part 2") && Span::raw(text.as_str()).width() <= 26,
            "{text}"
        );
        assert!(
            spans.iter().any(|s| s.content == family),
            "a family stays one"
        );
        // what the filter matches is what lights up: "A", not the family before it
        let label = format!("{family} A");
        let item = crate::menu::Item::new("k", label.as_str(), "");
        let mut menu = crate::menu::Menu::new(vec![item], false);
        menu.edit(|q| *q = "A".into());
        let lit = row_label(&label, &menu.matches[0].1, Style::new(), None);
        let lit: Vec<&str> = (lit.iter().filter(|s| s.style.fg == Some(MATCH)))
            .map(|s| s.content.as_ref())
            .collect();
        assert_eq!(lit, ["A"]);
        // cut at the end, emoji stay whole too
        assert_eq!(fit("❤️".repeat(30), 9), "❤️❤️❤️❤️…");
    }

    #[test]
    fn long_titles_keep_their_season() {
        let special = "Attack on Titan Final Season THE FINAL CHAPTERS Special 2";
        assert_eq!(fit_middle(special, 26), "Attack on Titan…Special 2");
        let part = "Attack on Titan Final Season Part 2";
        assert_eq!(fit_middle(part, 26), "Attack on Titan Fin…Part 2");
        assert_eq!(fit_middle("Frieren", 26), "Frieren");
        // without spaces there's no season to keep: cut at the end
        assert_eq!(fit_middle("ビデオビデオビデオビデオ", 9), "ビデオビ…");
        // no room at all, or a trailing space, is no season either
        assert_eq!(fit_middle("Title ", 0), "…");
        // emoji are cut whole and measured as drawn
        let hearts = "❤️".repeat(20) + " Final Part 2";
        let cut = fit_middle(&hearts, 26);
        assert!(
            cut.ends_with("…Part 2") && Span::raw(cut.as_str()).width() <= 26,
            "{cut}"
        );
    }
}

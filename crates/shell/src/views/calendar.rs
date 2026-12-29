//! The calendar: a month and the day's agenda, in a panel of its own.
use crate::state::*;
use crate::ui::*;
use smooth_core::date::{clock, minutes, Date};
use smooth_core::i18n::{long_date, tr, weekday_short};
use smooth_core::rect;

const W: f32 = 600.0;
const PAD: f32 = 18.0;
/// How many event titles a day cell can hold.
const MAX_LINES: usize = 4;
const GAP: f32 = 4.0;
const COL_GAP: f32 = 6.0;
const CELL_PAD_X: f32 = 8.0;
const CELL_PAD_Y: f32 = 6.0;
const NUM_H: f32 = 18.0;
const LINE_H: f32 = 17.0;
const FONT: f32 = 12.0;

fn row_height(lines: usize) -> f32 {
    CELL_PAD_Y * 2.0 + NUM_H + lines as f32 * LINE_H
}

fn grid_start(st: &State) -> Date {
    (if st.month { Date::new(st.day.y, st.day.m, 1) } else { st.day }).week_start(st.cfg.general.week_starts_monday)
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    let first = Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
/// One line for each calendar that has something to say on the busiest day of this week.
fn week_lines(st: &State, first: Date, week: usize) -> usize {
    (0..7).map(|i| st.day_titles(first.add((week * 7 + i) as i64)).len()).max().unwrap_or(0).min(MAX_LINES)
}
fn agenda_height(st: &State) -> f32 {
    let n = st.agenda(st.day).len();
    if n == 0 {
        40.0
    } else {
        n.min(4) as f32 * 40.0
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let first = grid_start(st);
    let weeks = weeks(st);
    let rows: f32 = (0..weeks).map(|week| row_height(week_lines(st, first, week))).sum::<f32>() + weeks.saturating_sub(1) as f32 * GAP;
    let h = PAD + 34.0 + 22.0 + rows + 8.0 + agenda_height(st) + 8.0 + 40.0 + PAD;
    (W, h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let today = st.today();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(if st.month { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = smooth_core::i18n::month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(if st.month { g::DOWN } else { g::UP }, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);

    let first = grid_start(st);
    let names = a.cut_top(22.0).columns(7, COL_GAP);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    let weeks = weeks(st);
    for week in 0..weeks {
        if week > 0 {
            a.cut_top(GAP);
        }
        let lines = week_lines(st, first, week);
        for (i, r) in a.cut_top(row_height(lines)).columns(7, COL_GAP).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let outside = st.month && d.m != st.day.m;
            if on {
                ui.p.fill(r, 10.0, c.accent.alpha(0.22));
                ui.p.stroke(r, 10.0, 1.5, c.accent);
            } else {
                ui.p.fill(r, 10.0, c.card);
                if d == today {
                    ui.p.stroke(r, 10.0, 1.5, c.accent);
                }
            }
            let (num_col, label) = if on {
                (c.accent, c.text)
            } else if outside {
                (c.faint, c.faint)
            } else if d == today {
                (c.accent, c.dim)
            } else {
                (c.text, c.dim)
            };
            let body = r.inset(CELL_PAD_X, CELL_PAD_Y);
            let number = d.d.to_string();
            ui.text(&number, rect(body.x, body.y, body.w, NUM_H), FONT, 600, num_col);
            if st.day_dotted(d) {
                let x = body.x + ui.p.measure(&number, FONT, 600) + 7.0;
                ui.p.circle(x, body.y + NUM_H / 2.0, 2.0, if outside { c.faint } else { c.accent });
            }
            let mut rows = rect(body.x, body.y + NUM_H, body.w, lines as f32 * LINE_H);
            for title in st.day_titles(d).into_iter().take(lines) {
                ui.text(title, rows.cut_top(LINE_H), FONT, 400, label);
            }
            ui.spot(r, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
    }
    for (i, (start, end, title, place, own)) in list.iter().take(4).enumerate() {
        let mut r = a.cut_top(40.0).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if i == 3 && list.len() > 4 {
            ui.right(&format!("+{}", list.len() - 4), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(40.0), Field::Agenda, hint, Some(g::ADD), 13.0);
}

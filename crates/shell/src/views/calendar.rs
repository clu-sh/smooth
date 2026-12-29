//! The calendar: a month and the day's agenda, in a panel of its own.
use crate::state::*;
use crate::ui::*;
use smooth_core::date::Date;
use smooth_core::i18n::{tr, weekday_short};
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
    let (first, _) = st.month_of(st.day);
    (if st.month { first } else { st.day }).week_start(st.first_day())
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    let (first, len) = st.month_of(st.day);
    let start = first.week_start(st.first_day());
    ((first.days() - start.days() + len) as usize).div_ceil(7)
}
/// Lines in one day: the second calendar, then one for each calendar that has something to say.
fn day_lines(st: &State, day: Date) -> usize {
    st.second(day).is_some() as usize + st.day_titles(day).len()
}
fn week_lines(st: &State, first: Date, week: usize) -> usize {
    (0..7).map(|i| day_lines(st, first.add((week * 7 + i) as i64))).max().unwrap_or(0).min(MAX_LINES)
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
    let step = |n: i64| Act::Day(st.leaf(n, st.month));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = st.month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(if st.month { g::DOWN } else { g::UP }, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);
    if let Some(o) = st.second(st.day).filter(|o| ui.p.measure(&o.full, 12.0, 400) <= head.w) {
        ui.text(&o.full, head, 12.0, 400, c.faint);
    }

    let first = grid_start(st);
    let names = a.cut_top(22.0).columns(7, COL_GAP);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    let weeks = weeks(st);
    let (from, len) = st.month_of(st.day);
    let grid_h: f32 = (0..weeks).map(|week| row_height(week_lines(st, first, week))).sum::<f32>() + weeks.saturating_sub(1) as f32 * GAP;
    ui.out.leaves = Some(rect(a.x, a.y, a.w, 34.0 + 22.0 + grid_h));
    for week in 0..weeks {
        if week > 0 {
            a.cut_top(GAP);
        }
        let lines = week_lines(st, first, week);
        for (i, r) in a.cut_top(row_height(lines)).columns(7, COL_GAP).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let outside = st.month && !(0..len).contains(&(d.days() - from.days()));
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
            let number = st.day_number(d);
            ui.text(&number, rect(body.x, body.y, body.w, NUM_H), FONT, 600, num_col);
            if st.day_dotted(d) {
                let x = body.x + ui.p.measure(&number, FONT, 600) + 7.0;
                ui.p.circle(x, body.y + NUM_H / 2.0, 2.0, if outside { c.faint } else { c.accent });
            }
            let mut rows = rect(body.x, body.y + NUM_H, body.w, lines as f32 * LINE_H);
            let mut detail = String::new();
            if let Some(o) = st.second(d) {
                let color = if on || outside {
                    label
                } else if o.marked(st.cfg.general.second_calendar) {
                    c.accent
                } else {
                    label
                };
                let short = if o.first() && ui.p.measure(&o.title, FONT, 400) <= body.w { &o.title } else { &o.number };
                ui.text(short, rows.cut_top(LINE_H), FONT, 400, color);
                detail = o.full.clone();
            }
            for title in st.day_titles(d).into_iter().take(lines) {
                ui.text(title, rows.cut_top(LINE_H), FONT, 400, label);
            }
            let spot = ui.spot(r, &st.long_date(d), 12.0, Act::Day(d));
            spot.role = Role::Radio(on);
            spot.detail = detail;
        }
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
    } else {
        let area = a.cut_top(agenda_height(st));
        ui.out.day = Some((area, list.len() as f32 * 40.0));
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(40.0), Field::Agenda, hint, Some(g::ADD), 13.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};

    #[test]
    fn every_event_of_a_full_day_can_be_reached() {
        let easel = Easel::new();
        let mut st = state();
        st.own = (8..15).map(|h| smooth_core::store::OwnEvent { title: "Lunch".into(), start: st.day.at(h * 60) }).collect();
        let ctx = screen(1080.0);
        let (list, total) = easel.draw(&st, ctx, size(&st, ctx), draw).day.unwrap();
        assert_eq!((list.h, total), (4.0 * 40.0, 7.0 * 40.0));
        let rows = easel.draw(&st, ctx, (list.w, total), crate::views::day).spots;
        assert_eq!(rows.iter().filter(|s| matches!(s.act, Act::EventDelete(_))).count(), 7);
    }
}

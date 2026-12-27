//! Gantt-Diagramme.

use crate::date::Date;
use crate::model::{GanttPlan, GanttTask};
use crate::svg::{
    ACCENT, ACCENT_TINT, Head, INK, LEFT_MARGIN, MONO, MONO_WIDTH, MUTED, MUTED_TINT, PAPER, RULE,
    RULE_SOLID, SANS, SANS_WIDTH, SOFT, ZONE_FILL, content_top, esc, finish, legend_text, round4,
    text_width, truncate,
};

const ROW_HEIGHT: i64 = 40;
const BAR_HEIGHT: i64 = 24;
const PHASE_PAD_TOP: i64 = 16;
const PHASE_GAP: i64 = 12;
const RIGHT_MARGIN: i64 = 40;
const MIN_TIMELINE_W: i64 = 680;

/// Zeitachse: rechnet Daten in x-Positionen um.
struct Axis {
    start: Date,
    end: Date,
    total_days: i64,
    x: i64,
    width: i64,
}

impl Axis {
    fn x_for(&self, date: Date) -> f64 {
        let share = date.days_since(self.start) as f64 / self.total_days as f64;
        self.x as f64 + share * self.width as f64
    }

    fn ticks(&self) -> Vec<(Date, String)> {
        let month_day = |date: Date| {
            let (_, month, day) = date.civil();
            format!("{month:02}-{day:02}")
        };
        if self.total_days <= 21 {
            return self.every((self.total_days / 7).max(1), month_day);
        }
        if self.total_days <= 120 {
            let step = if self.total_days <= 70 { 7 } else { 14 };
            return self.every(step, |date| {
                format!("W{:02} ({})", date.iso_week(), month_day(date))
            });
        }
        std::iter::successors(Some(self.start.first_of_month()), |date| {
            Some(date.first_of_next_month())
        })
        .take_while(|date| *date <= self.end)
        .filter(|date| *date >= self.start)
        .map(|date| {
            let (year, month, _) = date.civil();
            (date, format!("{year:04}-{month:02}"))
        })
        .collect()
    }

    fn every(&self, step: i64, label: impl Fn(Date) -> String) -> Vec<(Date, String)> {
        std::iter::successors(Some(self.start), |date| Some(date.plus_days(step)))
            .take_while(|date| *date <= self.end)
            .map(|date| (date, label(date)))
            .collect()
    }
}

/// Aufeinanderfolgende Aufgaben derselben Phase mit ihrer Lage.
struct Group<'a> {
    phase: &'a str,
    top_y: i64,
    first_row_y: i64,
    tasks: &'a [GanttTask],
}

pub fn render(plan: &GanttPlan) -> String {
    let tasks = &plan.tasks;
    let Some(min_date) = tasks.iter().map(|task| task.start).min() else {
        return String::new(); // Der Parser lehnt leere Pläne ab.
    };
    let mut max_date = tasks.iter().map(|task| task.end).max().unwrap_or(min_date);
    if max_date <= min_date {
        max_date = min_date.plus_days(7);
    }
    let today = plan.today;
    let start = today.map_or(min_date, |today| min_date.min(today));
    let end = today
        .map_or(max_date, |today| max_date.max(today))
        .plus_days(1);
    let total_days = end.days_since(start);

    let longest_text = tasks
        .iter()
        .map(|task| {
            let text = text_width(&task.text, 11.0, SANS_WIDTH);
            text.max(text_width(&task.phase.to_uppercase(), 7.5, MONO_WIDTH))
        })
        .fold(0.0, f64::max);
    let label_w = round4((longest_text + 28.0).clamp(200.0, 320.0));
    let timeline_w = if total_days <= 60 {
        round4(MIN_TIMELINE_W.max(total_days * 14) as f64)
    } else {
        MIN_TIMELINE_W
    };
    let axis = Axis {
        start,
        end,
        total_days,
        x: LEFT_MARGIN + label_w,
        width: timeline_w,
    };
    let width = axis.x + timeline_w + RIGHT_MARGIN;
    let right = width - RIGHT_MARGIN;

    let axis_y = content_top(&plan.subtitle) + 16;
    let (groups, chart_bottom) = layout(tasks, axis_y + 12);
    let legend_y = chart_bottom + 24;

    let desc = format!(
        "Gantt chart '{}' with {} item(s) from {min_date} to {max_date}.",
        plan.title,
        tasks.len()
    );
    let mut out = Head {
        prefix: "gantt",
        eyebrow: "GANTT",
        title: &plan.title,
        subtitle: &plan.subtitle,
        desc: &desc,
        width,
        height: round4((legend_y + 28) as f64),
    }
    .lines();

    let line_y = axis_y + 4;
    out.push(format!(
        r#"  <line x1="{LEFT_MARGIN}" y1="{line_y}" x2="{right}" y2="{line_y}" stroke="{RULE_SOLID}" stroke-width="1"/>"#
    ));
    for (date, label) in axis.ticks() {
        let x = axis.x_for(date);
        // Zu nah am rechten Rand wäre die Beschriftung abgeschnitten.
        if x > (right - 18) as f64 {
            continue;
        }
        out.push(format!(
            r#"  <line x1="{x:.1}" y1="{line_y}" x2="{x:.1}" y2="{}" stroke="{RULE}" stroke-width="1"/>"#,
            chart_bottom - PHASE_GAP
        ));
        out.push(format!(
            r#"  <text x="{x:.1}" y="{}" font-family="{MONO}" font-size="8" fill="{SOFT}">{label}</text>"#,
            axis_y - 2
        ));
    }

    for group in groups.iter().filter(|group| !group.phase.is_empty()) {
        let top_y = group.top_y;
        out.push(format!(
            r#"  <rect x="{}" y="{top_y}" width="{}" height="{}" rx="6" fill="{ZONE_FILL}" stroke="{RULE}" stroke-width="0.8"/>"#,
            LEFT_MARGIN - 8,
            right - LEFT_MARGIN + 16,
            group.first_row_y - top_y + group.tasks.len() as i64 * ROW_HEIGHT
        ));
        out.push(format!(
            r#"  <text x="{LEFT_MARGIN}" y="{}" font-family="{MONO}" font-size="7.5" letter-spacing="0.14em" fill="{SOFT}">{}</text>"#,
            top_y + 12,
            esc(&group.phase.to_uppercase())
        ));
    }

    if let Some(today) = today {
        let x = axis.x_for(today);
        out.push(format!(
            r#"  <line x1="{x:.1}" y1="{line_y}" x2="{x:.1}" y2="{}" stroke="{MUTED}" stroke-width="1.2" stroke-dasharray="4,3"/>"#,
            chart_bottom - 4
        ));
        out.push(format!(
            r#"  <text x="{:.1}" y="{}" font-family="{MONO}" font-size="7.5" fill="{MUTED}">{today}</text>"#,
            x + 4.0,
            chart_bottom - 6
        ));
    }

    for group in &groups {
        let mut row_y = group.first_row_y;
        for task in group.tasks {
            out.push(format!(
                r#"  <text x="{LEFT_MARGIN}" y="{}" font-family="{SANS}" font-size="11" font-weight="600" fill="{}">{}</text>"#,
                row_y + 24,
                if task.focal { ACCENT } else { INK },
                esc(&truncate(&task.text, (label_w - 16) as f64, 11.0, SANS_WIDTH))
            ));
            if task.milestone {
                push_milestone(&mut out, task, axis.x_for(task.start), row_y, right);
            } else {
                push_bar(&mut out, task, &axis, row_y);
            }
            row_y += ROW_HEIGHT;
        }
    }

    push_legend(&mut out, legend_y, right, today.is_some());
    finish(out)
}

/// Verteilt die Aufgaben auf Phasen und liefert dazu die Unterkante des Diagramms.
fn layout(tasks: &[GanttTask], top: i64) -> (Vec<Group<'_>>, i64) {
    let mut y = top;
    let groups = tasks
        .chunk_by(|a, b| a.phase == b.phase)
        .map(|tasks| {
            let phase = tasks.first().map_or("", |task| task.phase.as_str());
            let top_y = y;
            let first_row_y = top_y + if phase.is_empty() { 0 } else { PHASE_PAD_TOP };
            y = first_row_y + tasks.len() as i64 * ROW_HEIGHT + PHASE_GAP;
            Group {
                phase,
                top_y,
                first_row_y,
                tasks,
            }
        })
        .collect();
    (groups, y)
}

fn push_milestone(out: &mut Vec<String>, task: &GanttTask, x: f64, row_y: i64, right: i64) {
    const R: f64 = 7.0;
    let y = row_y as f64 + ROW_HEIGHT as f64 / 2.0;
    let (left_x, right_x, top_y, bottom_y) = (x - R, x + R, y - R, y + R);
    out.push(format!(
        r#"  <polygon points="{x:.1},{top_y:.1} {right_x:.1},{y:.1} {x:.1},{bottom_y:.1} {left_x:.1},{y:.1}" fill="{}" stroke="{PAPER}" stroke-width="1"/>"#,
        if task.focal { ACCENT } else { INK }
    ));
    let date = task.start.to_string();
    let date_w = text_width(&date, 8.0, MONO_WIDTH);
    // Das Datum steht rechts, am Rand des Diagramms links der Raute.
    let mut date_x = x + R + 6.0;
    if date_x + date_w > right as f64 {
        date_x = x - R - 6.0 - date_w;
    }
    out.push(format!(
        r#"  <text x="{date_x:.1}" y="{:.1}" font-family="{MONO}" font-size="8" fill="{SOFT}">{date}</text>"#,
        y + 3.0
    ));
}

fn push_bar(out: &mut Vec<String>, task: &GanttTask, axis: &Axis, row_y: i64) {
    let x = axis.x_for(task.start);
    let bar_w = (axis.x_for(task.end) - x).max(8.0);
    let (fill, stroke) = if task.focal {
        (ACCENT_TINT, ACCENT)
    } else {
        (MUTED_TINT, MUTED)
    };
    out.push(format!(
        r#"  <rect x="{x:.1}" y="{}" width="{bar_w:.1}" height="{BAR_HEIGHT}" rx="4" fill="{fill}" stroke="{stroke}" stroke-width="1"/>"#,
        row_y + 8
    ));
    let duration = task.duration.to_string();
    if bar_w >= text_width(&duration, 8.5, MONO_WIDTH) + 14.0 {
        out.push(format!(
            r#"  <text x="{:.1}" y="{}" font-family="{MONO}" font-size="8.5" fill="{}">{duration}</text>"#,
            x + 7.0,
            row_y + 23,
            if task.focal { ACCENT } else { INK }
        ));
    }
}

fn push_legend(out: &mut Vec<String>, legend_y: i64, right: i64, with_today: bool) {
    let rule_y = legend_y - 12;
    let (top_y, middle_y, bottom_y) = (legend_y - 4, legend_y + 1, legend_y + 6);
    out.push(format!(
        r#"  <line x1="{LEFT_MARGIN}" y1="{rule_y}" x2="{right}" y2="{rule_y}" stroke="{RULE}" stroke-width="1"/>"#
    ));
    let mut x = LEFT_MARGIN as f64;
    for (label, fill, stroke, advance) in [
        ("Task", MUTED_TINT, MUTED, 78.0),
        ("Focal", ACCENT_TINT, ACCENT, 82.0),
    ] {
        out.push(format!(
            r#"  <rect x="{x:.1}" y="{top_y}" width="18" height="10" rx="2" fill="{fill}" stroke="{stroke}" stroke-width="1"/>"#
        ));
        out.push(legend_text(x + 24.0, legend_y, label));
        x += advance;
    }
    out.push(format!(
        r#"  <polygon points="{0:.1},{top_y} {1:.1},{middle_y} {0:.1},{bottom_y} {x:.1},{middle_y}" fill="{INK}"/>"#,
        x + 6.0,
        x + 12.0
    ));
    out.push(legend_text(x + 18.0, legend_y, "Milestone"));
    if with_today {
        x += 96.0;
        out.push(format!(
            r#"  <line x1="{x:.1}" y1="{middle_y}" x2="{:.1}" y2="{middle_y}" stroke="{MUTED}" stroke-width="1.2" stroke-dasharray="4,3"/>"#,
            x + 18.0
        ));
        out.push(legend_text(x + 24.0, legend_y, "Today"));
    }
}

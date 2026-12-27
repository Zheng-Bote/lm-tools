//! Swimlane-Diagramme.

use std::collections::{HashMap, VecDeque};

use crate::model::{SwimlaneDiagram, SwimlaneEdge, SwimlaneStep};
use crate::svg::{
    ACCENT, ACCENT_TINT, Head, INK, LEFT_MARGIN, MONO, MONO_WIDTH, MUTED, PAPER, RULE, RULE_SOLID,
    SANS, SANS_WIDTH, SOFT, ZONE_FILL, content_top, esc, finish, legend_text, round4, text_width,
    truncate,
};

const RIGHT_MARGIN: i64 = 36;
const NODE_W: i64 = 160;
const NODE_H: i64 = 56;
const COL_GAP: i64 = 84;
const NODE_ROW_GAP: i64 = 20;
const LANE_PAD_Y: i64 = 24;
const LANE_HEADER_W: i64 = 148;
const WATERMARK_THRESHOLD: i64 = 500;
const WATERMARK_STEP: i64 = 600;

/// Spalte je Schritt: Länge des längsten Wegs dorthin. `None` bei einem Zyklus.
pub fn columns<'a>(
    steps: &'a [SwimlaneStep],
    edges: &'a [SwimlaneEdge],
) -> Option<HashMap<&'a str, usize>> {
    let mut incoming: HashMap<&str, usize> = HashMap::new();
    let mut outgoing: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in edges {
        *incoming.entry(&edge.target).or_default() += 1;
        outgoing.entry(&edge.source).or_default().push(&edge.target);
    }
    let mut queue: VecDeque<&str> = steps
        .iter()
        .map(|step| step.id.as_str())
        .filter(|id| !incoming.contains_key(id))
        .collect();
    let mut depth: HashMap<&str, usize> = steps.iter().map(|step| (step.id.as_str(), 0)).collect();
    let mut visited = 0;
    while let Some(id) = queue.pop_front() {
        visited += 1;
        let next_depth = depth.get(id).copied().unwrap_or_default() + 1;
        for target in outgoing.get(id).into_iter().flatten().copied() {
            let target_depth = depth.entry(target).or_default();
            *target_depth = next_depth.max(*target_depth);
            if let Some(open) = incoming.get_mut(target) {
                *open -= 1;
                if *open == 0 {
                    queue.push_back(target);
                }
            }
        }
    }
    (visited == steps.len()).then_some(depth)
}

pub fn render(diagram: &SwimlaneDiagram) -> String {
    // Der Parser lehnt Zyklen ab.
    let column_of = columns(&diagram.steps, &diagram.edges).unwrap_or_default();
    let num_cols = column_of.values().max().map_or(1, |max| max + 1);

    // Schritte derselben Lane und Spalte werden gestapelt.
    let mut cells: HashMap<(&str, usize), Vec<&SwimlaneStep>> = HashMap::new();
    let mut tallest: HashMap<&str, usize> = HashMap::new();
    for step in &diagram.steps {
        let column = column_of.get(step.id.as_str()).copied().unwrap_or(0);
        let stack = cells.entry((&step.lane, column)).or_default();
        stack.push(step);
        let height = tallest.entry(&step.lane).or_default();
        *height = stack.len().max(*height);
    }

    let lanes_top = content_top(&diagram.subtitle) + 12;
    let area_x = LEFT_MARGIN + LANE_HEADER_W;
    let cols = num_cols as i64;
    let area_w = round4((cols * NODE_W + (cols - 1) * COL_GAP + 48) as f64);
    let width = area_x + area_w + RIGHT_MARGIN;
    let right = width - RIGHT_MARGIN;

    // Oberkante und Höhe je Lane. Steht ein Name doppelt in `lanes`, gilt die letzte Lage.
    let mut bounds: HashMap<&str, (i64, i64)> = HashMap::new();
    let mut chart_bottom = lanes_top;
    for lane in &diagram.lanes {
        let stacked = tallest.get(lane.as_str()).copied().unwrap_or(1);
        let height = round4((stack_height(stacked) + 2 * LANE_PAD_Y) as f64);
        bounds.insert(lane, (chart_bottom, height));
        chart_bottom += height;
    }
    let lanes: Vec<(&str, i64, i64)> = diagram
        .lanes
        .iter()
        .filter_map(|lane| {
            let (y, height) = bounds.get(lane.as_str())?;
            Some((lane.as_str(), *y, *height))
        })
        .collect();
    let legend_y = chart_bottom + 24;

    // Linke obere Ecke je Knoten.
    let mut nodes: HashMap<&str, (f64, f64)> = HashMap::new();
    for ((lane, column), stack) in &cells {
        let Some((lane_y, lane_h)) = bounds.get(lane) else {
            continue;
        };
        let x = area_x + 24 + *column as i64 * (NODE_W + COL_GAP);
        let mut y = *lane_y as f64 + (lane_h - stack_height(stack.len())) as f64 / 2.0;
        for step in stack {
            nodes.insert(&step.id, (x as f64, y));
            y += (NODE_H + NODE_ROW_GAP) as f64;
        }
    }

    let desc = format!(
        "Swimlane diagram '{}' with {} lane(s), {} step(s), and {} transition(s).",
        diagram.title,
        diagram.lanes.len(),
        diagram.steps.len(),
        diagram.edges.len()
    );
    let mut out = Head {
        prefix: "swimlane",
        eyebrow: "SWIMLANE",
        title: &diagram.title,
        subtitle: &diagram.subtitle,
        desc: &desc,
        width,
        height: round4((legend_y + 28) as f64),
    }
    .lines();

    for (index, (lane, y, height)) in lanes.iter().enumerate() {
        if index % 2 == 0 {
            out.push(format!(
                r#"  <rect x="{LEFT_MARGIN}" y="{y}" width="{}" height="{height}" fill="{ZONE_FILL}"/>"#,
                right - LEFT_MARGIN
            ));
        }
        out.push(format!(
            r#"  <line x1="{LEFT_MARGIN}" y1="{y}" x2="{right}" y2="{y}" stroke="{RULE}" stroke-width="1"/>"#
        ));
        let label = truncate(
            &lane.to_uppercase(),
            (LANE_HEADER_W - 20) as f64,
            8.0,
            MONO_WIDTH,
        );
        out.push(format!(
            r#"  <text x="{}" y="{:.1}" font-family="{MONO}" font-size="8" letter-spacing="0.14em" fill="{SOFT}">{}</text>"#,
            LEFT_MARGIN + 8,
            *y as f64 + *height as f64 / 2.0 + 3.0,
            esc(&label)
        ));
    }
    out.push(format!(
        r#"  <line x1="{LEFT_MARGIN}" y1="{chart_bottom}" x2="{right}" y2="{chart_bottom}" stroke="{RULE_SOLID}" stroke-width="1"/>"#
    ));
    out.push(format!(
        r#"  <line x1="{area_x}" y1="{lanes_top}" x2="{area_x}" y2="{chart_bottom}" stroke="{RULE}" stroke-width="1"/>"#
    ));

    push_watermarks(&mut out, &lanes, area_x, area_w);
    push_edges(&mut out, &diagram.edges, &nodes);
    for step in &diagram.steps {
        if let Some((x, y)) = nodes.get(step.id.as_str()) {
            push_node(&mut out, step, *x, *y);
        }
    }
    push_legend(&mut out, legend_y, right);
    finish(out)
}

fn stack_height(steps: usize) -> i64 {
    let steps = steps as i64;
    steps * NODE_H + (steps - 1) * NODE_ROW_GAP
}

/// Wiederholt die Namen langer Lanes blass im Hintergrund.
fn push_watermarks(out: &mut Vec<String>, lanes: &[(&str, i64, i64)], area_x: i64, area_w: i64) {
    if area_w <= WATERMARK_THRESHOLD {
        return;
    }
    let mut marks = Vec::new();
    for (lane, y, height) in lanes {
        let text = esc(&truncate(&lane.to_uppercase(), 180.0, 14.0, MONO_WIDTH));
        let mut offset = WATERMARK_STEP;
        while offset + 200 <= area_w {
            marks.push(format!(
                r#"    <text x="{}" y="{}" font-family="{MONO}" font-size="14" letter-spacing="0.18em" fill="{MUTED}" opacity="0.30">{text}</text>"#,
                area_x + offset,
                y + height - 12
            ));
            offset += WATERMARK_STEP;
        }
    }
    if !marks.is_empty() {
        out.push(r#"  <g aria-hidden="true">"#.to_owned());
        out.append(&mut marks);
        out.push("  </g>".to_owned());
    }
}

/// Zeichnet alle Pfeile und darüber ihre Beschriftungen.
fn push_edges(out: &mut Vec<String>, edges: &[SwimlaneEdge], nodes: &HashMap<&str, (f64, f64)>) {
    // Pfeile am selben Knoten verteilen sich über dessen Höhe, damit sie sich nicht decken.
    let mut by_source: HashMap<&str, Vec<&SwimlaneEdge>> = HashMap::new();
    let mut by_target: HashMap<&str, Vec<&SwimlaneEdge>> = HashMap::new();
    for edge in edges {
        by_source.entry(&edge.source).or_default().push(edge);
        by_target.entry(&edge.target).or_default().push(edge);
    }
    let port = |group: Option<&Vec<&SwimlaneEdge>>, edge: &SwimlaneEdge| {
        let group = group.map_or(&[][..], Vec::as_slice);
        // Völlig gleiche Übergänge teilen sich den ersten Platz.
        let index = group.iter().position(|other| *other == edge).unwrap_or(0);
        NODE_H as f64 * (index + 1) as f64 / (group.len() + 1) as f64
    };

    let mut labels = Vec::new();
    for edge in edges {
        let (Some((source_x, source_y)), Some((x2, target_y))) = (
            nodes.get(edge.source.as_str()),
            nodes.get(edge.target.as_str()),
        ) else {
            continue;
        };
        let y1 = source_y + port(by_source.get(edge.source.as_str()), edge);
        let y2 = target_y + port(by_target.get(edge.target.as_str()), edge);
        let (path, label_x, label_y) = connector(source_x + NODE_W as f64, y1, *x2, y2);
        let (stroke, stroke_w, marker) = if edge.focal {
            (ACCENT, "1.5", "url(#arrow-accent)")
        } else {
            (MUTED, "1.1", "url(#arrow)")
        };
        out.push(format!(
            r#"  <path d="{path}" fill="none" stroke="{stroke}" stroke-width="{stroke_w}" marker-end="{marker}"/>"#
        ));
        if edge.label.is_empty() {
            continue;
        }
        let label = truncate(
            &edge.label.to_uppercase(),
            (COL_GAP - 12) as f64,
            7.5,
            MONO_WIDTH,
        );
        let mask_w = round4((text_width(&label, 7.5, MONO_WIDTH) + 8.0).max(24.0));
        let mask_y = label_y - 6.0;
        labels.push(format!(
            r#"  <rect x="{:.1}" y="{mask_y:.1}" width="{mask_w}" height="12" rx="2" fill="{PAPER}"/>"#,
            label_x - mask_w as f64 / 2.0
        ));
        labels.push(format!(
            r#"  <text x="{label_x:.1}" y="{:.1}" text-anchor="middle" font-family="{MONO}" font-size="7.5" letter-spacing="0.06em" fill="{}">{}</text>"#,
            mask_y + 9.0,
            if edge.focal { ACCENT } else { SOFT },
            esc(&label)
        ));
    }
    out.append(&mut labels);
}

/// Rechtwinkliger Verbinder mit runden Ecken; dazu die Mitte der Beschriftung.
fn connector(x1: f64, y1: f64, x2: f64, y2: f64) -> (String, f64, f64) {
    let dy = y2 - y1;
    if dy.abs() < 1.0 {
        let path = format!("M {x1:.1} {y1:.1} L {x2:.1} {y2:.1}");
        return (path, (x1 + x2) / 2.0, y1 - 12.0);
    }
    let mid_x = x1 + (x2 - x1) / 2.0;
    let r = 8.0_f64
        .min(dy.abs() / 2.0)
        .min((mid_x - x1).abs())
        .min((x2 - mid_x).abs());
    let bend = if dy > 0.0 { r } else { -r };
    let path = format!(
        "M {x1:.1} {y1:.1} L {:.1} {y1:.1} Q {mid_x:.1} {y1:.1} {mid_x:.1} {:.1} L {mid_x:.1} {:.1} Q {mid_x:.1} {y2:.1} {:.1} {y2:.1} L {x2:.1} {y2:.1}",
        mid_x - r,
        y1 + bend,
        y2 - bend,
        mid_x + r
    );
    (path, mid_x, (y1 + y2) / 2.0)
}

fn push_node(out: &mut Vec<String>, step: &SwimlaneStep, x: f64, y: f64) {
    let (w, h) = (NODE_W as f64, NODE_H as f64);
    let (fill, stroke, stroke_w, ink) = if step.focal {
        (ACCENT_TINT, ACCENT, "1.3", ACCENT)
    } else {
        (PAPER, INK, "1", INK)
    };
    // Die deckende Fläche darunter verdeckt Pfeile hinter dem Knoten.
    out.push(format!(
        r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="{PAPER}"/>"#
    ));
    out.push(format!(
        r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="{fill}" stroke="{stroke}" stroke-width="{stroke_w}"/>"#
    ));
    let center_x = x + w / 2.0;
    let text_y = y + if step.duration.is_empty() { 32.0 } else { 25.0 };
    out.push(format!(
        r#"  <text x="{center_x:.1}" y="{text_y:.1}" text-anchor="middle" font-family="{SANS}" font-size="11" font-weight="600" fill="{ink}">{}</text>"#,
        esc(&truncate(&step.text, w - 20.0, 11.0, SANS_WIDTH))
    ));
    if !step.duration.is_empty() {
        out.push(format!(
            r#"  <text x="{center_x:.1}" y="{:.1}" text-anchor="middle" font-family="{MONO}" font-size="8.5" fill="{MUTED}">{}</text>"#,
            y + 41.0,
            step.duration
        ));
    }
}

fn push_legend(out: &mut Vec<String>, legend_y: i64, right: i64) {
    let rule_y = legend_y - 12;
    let arrow_y = legend_y + 1;
    let x = LEFT_MARGIN as f64;
    out.push(format!(
        r#"  <line x1="{LEFT_MARGIN}" y1="{rule_y}" x2="{right}" y2="{rule_y}" stroke="{RULE}" stroke-width="1"/>"#
    ));
    out.push(format!(
        r#"  <rect x="{x:.1}" y="{}" width="18" height="10" rx="2" fill="{PAPER}" stroke="{INK}" stroke-width="1"/>"#,
        legend_y - 4
    ));
    out.push(legend_text(x + 24.0, legend_y, "Step"));
    let x = x + 78.0;
    out.push(format!(
        r#"  <line x1="{x:.1}" y1="{arrow_y}" x2="{:.1}" y2="{arrow_y}" stroke="{ACCENT}" stroke-width="1.5" marker-end="url(#arrow-accent)"/>"#,
        x + 20.0
    ));
    out.push(legend_text(x + 26.0, legend_y, "Focal Handoff"));
}

//! Liest JSON und die Pipe-Kurzsyntax. Beide laufen durch dieselbe Prüfung.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value, json};

use crate::date::{Date, Duration};
use crate::model::{Diagram, GanttPlan, GanttTask, SwimlaneDiagram, SwimlaneEdge, SwimlaneStep};
use crate::swimlane;
use crate::text::{lines, strip};

type Object = Map<String, Value>;
type Result<T> = std::result::Result<T, String>;
/// Übersetzt die Felder einer Zeile in einen Eintrag der Liste.
type ParseRow = fn(&[&str]) -> Result<Value>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Auto,
    Json,
    Pipe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Kind {
    Gantt,
    Swimlane,
}

/// `kind` und `today` haben Vorrang vor den Angaben in der Eingabe.
pub fn parse(
    text: &str,
    format: Format,
    kind: Option<Kind>,
    today: Option<&str>,
) -> Result<Diagram> {
    let cleaned = strip(text.trim_start_matches('\u{feff}')).trim_start_matches('\u{feff}');
    if cleaned.is_empty() {
        return Err("input is empty".to_owned());
    }
    let is_json = format == Format::Json || (format == Format::Auto && cleaned.starts_with('{'));
    let (kind, mut data) = if is_json {
        parse_json(cleaned, kind)?
    } else {
        // Entfernte Leerzeilen am Anfang zählen für die Zeilennummern mit.
        let skipped = text.find(cleaned).unwrap_or(0);
        parse_pipe(cleaned, lines(&text[..skipped]).count(), kind)?
    };
    match kind {
        Kind::Gantt => {
            if let Some(today) = today {
                data.insert("today".to_owned(), today.into());
            }
            gantt(&data).map(Diagram::Gantt)
        }
        Kind::Swimlane => swimlane(&data).map(Diagram::Swimlane),
    }
}

fn parse_json(text: &str, kind: Option<Kind>) -> Result<(Kind, Object)> {
    let value = serde_json::from_str(text).map_err(|error| format!("invalid JSON: {error}"))?;
    let Value::Object(data) = value else {
        return Err("the JSON input must be an object".to_owned());
    };
    let kind = match kind {
        Some(kind) => kind,
        None => kind_from(&string(&data, "type")?)?,
    };
    Ok((kind, data))
}

fn kind_from(name: &str) -> Result<Kind> {
    match name.to_lowercase().as_str() {
        "gantt" => Ok(Kind::Gantt),
        "swimlane" => Ok(Kind::Swimlane),
        "" => Err("diagram type is missing; set 'type' in the input or use --type".to_owned()),
        _ => Err(format!(
            "unknown diagram type '{name}' (allowed: gantt, swimlane)"
        )),
    }
}

/// Wahrheitswert nach den Regeln von Python: leer und null gelten als falsch.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
    }
}

fn flag(data: &Object, key: &str) -> bool {
    data.get(key).is_some_and(truthy)
}

/// Text eines Felds ohne Leerzeichen am Rand; fehlende und leere Werte ergeben `""`.
fn string(data: &Object, key: &str) -> Result<String> {
    data.get(key)
        .filter(|value| truthy(value))
        .map_or_else(|| Ok(String::new()), |value| scalar(value, key))
}

fn string_or(data: &Object, key: &str, default: &str) -> Result<String> {
    if flag(data, key) {
        string(data, key)
    } else {
        Ok(default.to_owned())
    }
}

fn scalar(value: &Value, key: &str) -> Result<String> {
    match value {
        Value::String(text) => Ok(strip(text).to_owned()),
        Value::Number(number) => Ok(number.to_string()),
        Value::Bool(value) => Ok(if *value { "True" } else { "False" }.to_owned()),
        Value::Null | Value::Array(_) | Value::Object(_) => Err(format!("'{key}' must be a text")),
    }
}

fn objects<'a>(data: &'a Object, key: &str, kind: &str) -> Result<Vec<&'a Object>> {
    let items = data
        .get(key)
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .ok_or_else(|| format!("{kind} input needs a non-empty list '{key}'"))?;
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            item.as_object()
                .ok_or_else(|| format!("entry #{} in '{key}' must be an object", index + 1))
        })
        .collect()
}

fn gantt(data: &Object) -> Result<GanttPlan> {
    let today = string(data, "today")?;
    let today = if flag(data, "today") {
        Some(Date::parse(&today)?)
    } else {
        None
    };
    let tasks = objects(data, "tasks", "gantt")?
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            gantt_task(item).map_err(|error| format!("gantt task #{}: {error}", index + 1))
        })
        .collect::<Result<_>>()?;
    Ok(GanttPlan {
        title: string_or(data, "title", "Project Plan")?,
        subtitle: string(data, "subtitle")?,
        today,
        tasks,
    })
}

fn gantt_task(item: &Object) -> Result<GanttTask> {
    let required = |key: &str| {
        let value = item.get(key).ok_or_else(|| format!("'{key}' is missing"))?;
        scalar(value, key)
    };
    let start = Date::parse(&required("start")?)?;
    let text = required("text")?;
    if text.is_empty() {
        return Err("'text' is empty".to_owned());
    }
    let milestone = flag(item, "milestone");
    let duration = match item.get("duration") {
        None | Some(Value::Null) if milestone => "0d".to_owned(),
        None | Some(Value::Null) => String::new(),
        Some(value) => scalar(value, "duration")?,
    };
    if duration.is_empty() {
        return Err("'duration' is missing (or set milestone: true)".to_owned());
    }
    let duration = Duration::parse(&duration)?;
    if milestone && !duration.is_zero() {
        return Err(format!(
            "a milestone must have the duration 0d (found: '{duration}')"
        ));
    }
    Ok(GanttTask {
        start,
        end: duration.end_from(start)?,
        duration,
        text,
        phase: string(item, "phase")?,
        focal: flag(item, "focal"),
        milestone: duration.is_zero(),
    })
}

fn swimlane(data: &Object) -> Result<SwimlaneDiagram> {
    let fixed_lanes = match data.get("lanes") {
        None | Some(Value::Null) => None,
        Some(value) => Some(lane_names(value).ok_or("'lanes' must be a list of non-empty texts")?),
    };
    let lanes_are_fixed = fixed_lanes.is_some();
    let mut lanes = fixed_lanes.unwrap_or_default();
    let mut steps = Vec::new();
    let mut edges = Vec::new();
    let mut ids = HashSet::new();

    for (index, item) in objects(data, "steps", "swimlane")?.into_iter().enumerate() {
        let (id, lane, text) = (
            string(item, "id")?,
            string(item, "lane")?,
            string(item, "text")?,
        );
        if id.is_empty() || lane.is_empty() || text.is_empty() {
            return Err(format!(
                "swimlane step #{} needs 'id', 'lane', and 'text'",
                index + 1
            ));
        }
        if !ids.insert(id.clone()) {
            return Err(format!("duplicate step id '{id}'"));
        }
        if !lanes.contains(&lane) {
            if lanes_are_fixed {
                return Err(format!("unknown lane '{lane}' in step '{id}'"));
            }
            lanes.push(lane.clone());
        }
        let mut duration = string(item, "duration")?;
        if !duration.is_empty() {
            duration = Duration::parse(&duration)
                .map_err(|error| format!("step '{id}': {error}"))?
                .to_string();
        }
        if let Some(next) = item.get("next").filter(|next| truthy(next)) {
            let next = next
                .as_array()
                .ok_or_else(|| format!("'next' in step '{id}' must be a list"))?;
            for target in next {
                edges.push(edge(&id, target)?);
            }
        }
        steps.push(SwimlaneStep {
            id,
            lane,
            text,
            duration,
            focal: flag(item, "focal"),
        });
    }

    for edge in &edges {
        if !ids.contains(&edge.target) {
            return Err(format!(
                "unknown target '{}' in the transition from '{}'",
                edge.target, edge.source
            ));
        }
    }
    if swimlane::columns(&steps, &edges).is_none() {
        return Err("the swimlane contains a cycle; the flow must be acyclic".to_owned());
    }
    Ok(SwimlaneDiagram {
        title: string_or(data, "title", "Process Flow")?,
        subtitle: string(data, "subtitle")?,
        lanes,
        steps,
        edges,
    })
}

fn lane_names(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|lane| {
            let lane = strip(lane.as_str()?);
            (!lane.is_empty()).then(|| lane.to_owned())
        })
        .collect()
}

fn edge(source: &str, target: &Value) -> Result<SwimlaneEdge> {
    let source = source.to_owned();
    match target {
        Value::String(target) => Ok(SwimlaneEdge {
            source,
            target: strip(target).to_owned(),
            label: String::new(),
            focal: false,
        }),
        Value::Object(fields) => Ok(SwimlaneEdge {
            source,
            target: string(fields, "to")?,
            label: string(fields, "label")?,
            focal: flag(fields, "focal"),
        }),
        _ => Err(format!("invalid entry in 'next' of step '{source}'")),
    }
}

/// Übersetzt die Kurzsyntax in dieselbe Struktur wie das JSON.
fn parse_pipe(text: &str, skipped_lines: usize, kind: Option<Kind>) -> Result<(Kind, Object)> {
    let mut meta: HashMap<String, &str> = HashMap::new();
    let mut rows = Vec::new();
    for (index, line) in lines(text).enumerate() {
        let line = strip(line);
        if let Some(comment) = line.strip_prefix('#') {
            if let Some((key, value)) = comment.split_once(':') {
                meta.insert(strip(key).to_lowercase(), strip(value));
            }
        } else if !line.is_empty() {
            let fields: Vec<&str> = line.split('|').map(strip).collect();
            rows.push((skipped_lines + index + 1, fields));
        }
    }
    let kind = match kind {
        Some(kind) => kind,
        None => kind_from(meta.get("type").copied().unwrap_or_default())?,
    };

    let mut data = Object::new();
    for key in ["title", "subtitle", "today"] {
        if let Some(value) = meta.get(key) {
            data.insert(key.to_owned(), (*value).into());
        }
    }
    let (list, parse_row): (_, ParseRow) = match kind {
        Kind::Gantt => ("tasks", gantt_row),
        Kind::Swimlane => ("steps", swimlane_row),
    };
    let rows = rows
        .iter()
        .map(|(number, fields)| {
            parse_row(fields).map_err(|error| format!("line {number}: {error}"))
        })
        .collect::<Result<Vec<_>>>()?;
    data.insert(list.to_owned(), rows.into());
    if kind == Kind::Swimlane
        && let Some(lanes) = meta.get("lanes").filter(|lanes| !lanes.is_empty())
    {
        let lanes: Vec<&str> = lanes
            .split(',')
            .map(strip)
            .filter(|lane| !lane.is_empty())
            .collect();
        data.insert("lanes".to_owned(), lanes.into());
    }
    Ok((kind, data))
}

fn gantt_row(fields: &[&str]) -> Result<Value> {
    let [start, duration, text, flags @ ..] = fields else {
        return Err(
            "expected 'YYYY-MM-DD | duration | text [| phase=...] [| focal] [| milestone]'"
                .to_owned(),
        );
    };
    let mut phase = "";
    let (mut focal, mut milestone) = (false, false);
    for flag in flags.iter().filter(|flag| !flag.is_empty()) {
        match flag.split_once('=') {
            Some((key, value)) if key.eq_ignore_ascii_case("phase") => phase = strip(value),
            _ if flag.eq_ignore_ascii_case("focal") => focal = true,
            _ if flag.eq_ignore_ascii_case("milestone") => milestone = true,
            _ => return Err(format!("unknown flag '{flag}'")),
        }
    }
    Ok(json!({
        "start": start, "duration": duration, "text": text,
        "phase": phase, "focal": focal, "milestone": milestone,
    }))
}

fn swimlane_row(fields: &[&str]) -> Result<Value> {
    let [lane, id, text, rest @ ..] = fields else {
        return Err(
            "expected 'lane | id | text [| duration] [| -> target[:label][!focal]]'".to_owned(),
        );
    };
    let mut duration = "";
    let mut focal = false;
    let mut next = Vec::new();
    for field in rest.iter().filter(|field| !field.is_empty()) {
        if let Some(targets) = field.strip_prefix("->") {
            for target in targets.split(',').map(strip).filter(|t| !t.is_empty()) {
                next.push(transition(target)?);
            }
        } else if field.eq_ignore_ascii_case("focal") {
            focal = true;
        } else if duration.is_empty() {
            duration = field;
        } else {
            return Err(format!("unexpected field '{field}'"));
        }
    }
    Ok(json!({
        "lane": lane, "id": id, "text": text,
        "duration": duration, "focal": focal, "next": next,
    }))
}

/// Liest `ziel[:label][!focal]`; ein weiteres `->` davor ist erlaubt.
fn transition(raw: &str) -> Result<Value> {
    let spec = strip(raw.strip_prefix("->").unwrap_or(raw));
    let (spec, focal) = match spec.strip_suffix("!focal") {
        Some(spec) => (strip(spec), true),
        None => (spec, false),
    };
    let (target, label) = spec.split_once(':').unwrap_or((spec, ""));
    let target = strip(target);
    if target.is_empty() {
        return Err(format!("invalid transition target '{raw}'"));
    }
    Ok(json!({ "to": target, "label": strip(label), "focal": focal }))
}

//! Geprüfte Diagramme. Der Parser stellt sicher, dass Listen nicht leer sind, alle
//! Übergänge auf vorhandene Schritte zeigen und der Ablauf keinen Zyklus hat.

use crate::date::{Date, Duration};

#[derive(Debug)]
pub enum Diagram {
    Gantt(GanttPlan),
    Swimlane(SwimlaneDiagram),
}

#[derive(Debug)]
pub struct GanttPlan {
    pub title: String,
    pub subtitle: String,
    pub today: Option<Date>,
    pub tasks: Vec<GanttTask>,
}

#[derive(Debug)]
pub struct GanttTask {
    pub start: Date,
    pub end: Date,
    pub duration: Duration,
    pub text: String,
    pub phase: String,
    pub focal: bool,
    pub milestone: bool,
}

#[derive(Debug)]
pub struct SwimlaneDiagram {
    pub title: String,
    pub subtitle: String,
    pub lanes: Vec<String>,
    pub steps: Vec<SwimlaneStep>,
    pub edges: Vec<SwimlaneEdge>,
}

#[derive(Debug)]
pub struct SwimlaneStep {
    pub id: String,
    pub lane: String,
    pub text: String,
    pub duration: String,
    pub focal: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SwimlaneEdge {
    pub source: String,
    pub target: String,
    pub label: String,
    pub focal: bool,
}

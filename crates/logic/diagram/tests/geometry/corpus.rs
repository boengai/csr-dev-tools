//! The corpus, as it is committed.

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Rect {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Rect {
    pub(crate) const fn get(&self) -> logic_diagram::geometry::Rect {
        logic_diagram::geometry::Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct Xy {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[derive(Deserialize)]
pub(crate) struct Autopan {
    pub(crate) pane: [f64; 2],
    pub(crate) pointer: [f64; 2],
    pub(crate) speed: f64,
    pub(crate) distance: f64,
    pub(crate) step: [f64; 2],
}

#[derive(Deserialize)]
pub(crate) struct Bend {
    pub(crate) prev: [f64; 2],
    pub(crate) corner: [f64; 2],
    pub(crate) next: [f64; 2],
    pub(crate) size: f64,
    pub(crate) text: String,
}

#[derive(Deserialize)]
pub(crate) struct Bounds {
    #[serde(rename = "bounds")]
    pub(crate) rect: Rect,
    pub(crate) pane: [f64; 2],
    pub(crate) padding: f64,
    pub(crate) viewport: [f64; 3],
}

#[derive(Deserialize)]
pub(crate) struct Fit {
    pub(crate) nodes: Vec<Rect>,
    pub(crate) pane: [f64; 2],
    pub(crate) padding: f64,
    pub(crate) viewport: Option<[f64; 3]>,
}

#[derive(Deserialize)]
pub(crate) struct Measured {
    pub(crate) id: String,
    pub(crate) side: String,
    pub(crate) rect: Edges,
    pub(crate) size: [f64; 2],
    pub(crate) bounds: Rect,
    pub(crate) position: Xy,
}

#[derive(Deserialize)]
pub(crate) struct Edges {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Deserialize)]
pub(crate) struct Handles {
    pub(crate) zoom: f64,
    pub(crate) node: Edges,
    pub(crate) origin: Xy,
    #[serde(rename = "handles")]
    pub(crate) list: Vec<Measured>,
}

#[derive(Deserialize)]
pub(crate) struct Minimap {
    pub(crate) viewport: [f64; 3],
    pub(crate) nodes: Vec<Rect>,
    pub(crate) pane: [f64; 2],
    #[serde(rename = "fitView")]
    pub(crate) fit_view: bool,
    pub(crate) element: Option<[f64; 2]>,
    #[serde(rename = "viewBox")]
    pub(crate) view_box: [f64; 4],
}

#[derive(Deserialize)]
pub(crate) struct Number {
    pub(crate) value: f64,
    pub(crate) text: String,
}

#[derive(Deserialize)]
pub(crate) struct PathOptions {
    #[serde(rename = "borderRadius")]
    pub(crate) border_radius: Option<f64>,
    pub(crate) offset: Option<f64>,
    #[serde(rename = "stepPosition")]
    pub(crate) step_position: Option<f64>,
}

#[derive(Deserialize)]
pub(crate) struct Path {
    pub(crate) source: [f64; 2],
    pub(crate) target: [f64; 2],
    #[serde(rename = "sourceSide")]
    pub(crate) source_side: String,
    #[serde(rename = "targetSide")]
    pub(crate) target_side: String,
    pub(crate) options: PathOptions,
    #[serde(rename = "path")]
    pub(crate) d: String,
    pub(crate) label: [f64; 2],
    pub(crate) offset: [f64; 2],
}

#[derive(Deserialize)]
pub(crate) struct Points {
    pub(crate) viewport: [f64; 3],
    pub(crate) point: Xy,
    pub(crate) flow: Xy,
    pub(crate) screen: Xy,
}

#[derive(Deserialize)]
pub(crate) struct Relationship {
    pub(crate) source: [f64; 2],
    pub(crate) target: [f64; 2],
    #[serde(rename = "path")]
    pub(crate) d: String,
    pub(crate) label: [f64; 2],
    pub(crate) offset: [f64; 2],
}

#[derive(Deserialize)]
pub(crate) struct Zoom {
    pub(crate) pane: [f64; 2],
    pub(crate) from: [f64; 3],
    pub(crate) op: String,
    pub(crate) value: f64,
    pub(crate) around: Option<[f64; 2]>,
    pub(crate) to: [f64; 3],
}

#[derive(Deserialize)]
pub(crate) struct Corpus {
    pub(crate) autopan: Vec<Autopan>,
    pub(crate) bends: Vec<Bend>,
    pub(crate) bounds: Vec<Bounds>,
    pub(crate) fit: Vec<Fit>,
    pub(crate) handles: Vec<Handles>,
    pub(crate) minimap: Vec<Minimap>,
    pub(crate) numbers: Vec<Number>,
    pub(crate) path: Vec<Path>,
    pub(crate) points: Vec<Points>,
    pub(crate) relationship: Vec<Relationship>,
    pub(crate) zoom: Vec<Zoom>,
}

pub(crate) fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus.json")).unwrap()
}

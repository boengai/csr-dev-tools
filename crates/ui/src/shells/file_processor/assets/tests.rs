//! The `assets` output and what it draws, proven with a stand-in Tool and
//! stand-in files: no browser reads or decodes anything here, so a test says
//! when each run arrives and what it reports.

mod harness;
mod hostile;
mod pipeline;
mod saved;
mod shell;

use std::rc::Rc;

use dioxus::prelude::*;

use self::harness::*;
use super::run::AssetsRun;
use super::{Asset, AssetGroup, AssetText, AssetsOutput, AssetsProps};
use crate::frame::presentation::ToolPresentation;
use crate::shells::file_processor::props::TextBlock;

//! The files a Tool made, and what the shell keeps of them: a URL of each to
//! show it from, which is revoked when the result is replaced or closed.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use platform::object_url::ObjectUrl;

use super::output::{Asset, AssetText, AssetsOutput};
use crate::shells::file_processor::batch::names::Names;

/// A file the Tool made, and the URL its card shows it from.
pub(super) struct MadeAsset {
    asset: Asset,
    url: Option<ObjectUrl>,
}

impl MadeAsset {
    fn new(asset: Asset) -> Self {
        let url = ObjectUrl::new(&asset.bytes, &asset.mime_type)
            .inspect_err(|error| warn!("{} has no preview URL: {error}", asset.name))
            .ok();
        Self { asset, url }
    }

    pub(super) fn asset(&self) -> &Asset {
        &self.asset
    }

    pub(super) fn url(&self) -> Option<&str> {
        self.url.as_ref().map(ObjectUrl::as_str)
    }
}

pub(super) struct MadeGroup {
    pub(super) label: &'static str,
    pub(super) assets: Vec<Rc<MadeAsset>>,
}

/// What a run made.
pub(super) struct Made {
    groups: Vec<MadeGroup>,
    texts: Vec<AssetText>,
}

impl Made {
    /// The result, with the groups that hold nothing left out, as `main` does.
    pub(super) fn new(output: AssetsOutput) -> Self {
        let groups = (output.groups.into_iter())
            .filter(|group| !group.assets.is_empty())
            .map(|group| MadeGroup {
                label: group.label,
                assets: group
                    .assets
                    .into_iter()
                    .map(|asset| Rc::new(MadeAsset::new(asset)))
                    .collect(),
            })
            .collect();
        Self {
            groups,
            texts: output.texts,
        }
    }

    pub(super) fn groups(&self) -> &[MadeGroup] {
        &self.groups
    }

    pub(super) fn texts(&self) -> &[AssetText] {
        &self.texts
    }

    /// The ZIP's entries, as `main`'s `zipEntries`: every file at its path (its
    /// name if it has none), then each text that has one. A path is made safe,
    /// and one that is taken is numbered, since `logic-zip` refuses a path it
    /// cannot hold and the same path twice, either of which would fail the
    /// whole archive.
    pub(super) fn zip_entries(&self) -> Vec<(String, &[u8])> {
        let mut names = Names::default();
        let assets = (self.groups.iter().flat_map(|group| &group.assets)).map(|made| {
            let asset = made.asset();
            let path = asset.zip_path.as_deref().unwrap_or(&asset.name);
            (path, asset.bytes.as_slice())
        });
        let texts = (self.texts.iter()).filter_map(|text| {
            let path = text.zip_path.as_deref()?;
            Some((path, text.block.value.as_bytes()))
        });
        assets
            .chain(texts)
            .map(|(path, bytes)| (names.claim_path(path), bytes))
            .collect()
    }
}

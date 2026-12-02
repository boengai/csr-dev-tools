//! What the Tool holds, and how each thing the visitor does changes it: the
//! `useState` of `main`'s `OgPreview.tsx` and its `updateField`, apart from the
//! drawing.

use logic_og_preview::Config;

/// The five fields of the form, in the order `main` lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Title,
    Description,
    Image,
    SiteName,
    Url,
}

/// The fields as typed. The tags and the cards follow from them at every
/// moment, as `main`'s `useMemo` has it, so nothing waits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Form {
    config: Config,
}

impl Form {
    pub(crate) const fn config(&self) -> &Config {
        &self.config
    }

    /// A field was typed in.
    pub(crate) fn type_into(&mut self, field: Field, value: String) {
        let slot = match field {
            Field::Title => &mut self.config.title,
            Field::Description => &mut self.config.description,
            Field::Image => &mut self.config.image,
            Field::SiteName => &mut self.config.site_name,
            Field::Url => &mut self.config.url,
        };
        *slot = value;
    }
}

#[cfg(test)]
mod tests;

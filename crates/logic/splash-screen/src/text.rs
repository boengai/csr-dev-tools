//! The words: the names of the files and the HTML and JSON that name them
//! (`main`'s `slugify`, `generateSplashMetaTags` and `generateManifestIcons`).

use crate::{Device, MASKABLE_ICON_SIZES, Orientation, PWA_ICON_SIZES};

/// `main`'s `slugify`: lower case, quotes dropped, every run of anything but
/// `a`-`z` and `0`-`9` one `-`, and no `-` at either end.
pub fn slug(name: &str) -> String {
    let mut slug = String::new();
    for letter in name.chars().filter(|letter| *letter != '"') {
        if letter.is_ascii_alphanumeric() {
            slug.push(letter.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_owned()
}

impl Device {
    /// What the file is called: `iphone-17-pro-max-portrait.png`.
    pub fn file_name(&self, orientation: Orientation) -> String {
        format!("{}-{}.png", slug(self.name), orientation.name())
    }

    /// Where the file is in the ZIP.
    pub fn zip_path(&self, orientation: Orientation) -> String {
        format!("ios-splash/{}", self.file_name(orientation))
    }

    /// The device's screen as CSS says it, in points: `Math.round` of the
    /// pixels over the scale, which for a whole number of pixels is this.
    fn logical(&self) -> (u32, u32) {
        let scale = self.scale_factor;
        let points = |pixels: u32| (2 * pixels + scale) / (2 * scale);
        (points(self.width), points(self.height))
    }
}

/// `main`'s `generateSplashMetaTags`: a `<link>` for each device in each
/// orientation, three lines each, one after another.
pub fn meta_tags(devices: &[Device]) -> String {
    let mut tags = Vec::with_capacity(devices.len() * 2);
    for device in devices {
        let slug = slug(device.name);
        let (width, height) = device.logical();
        for orientation in Orientation::BOTH {
            let name = orientation.name();
            tags.push(format!(
                "<link rel=\"apple-touch-startup-image\"\n  href=\"/ios-splash/{slug}-{name}.png\"\n  media=\"(device-width: {width}px) and (device-height: {height}px) and (-webkit-device-pixel-ratio: {}) and (orientation: {name})\">",
                device.scale_factor
            ));
        }
    }
    tags.join("\n")
}

/// What an icon is called: `icon-192x192.png`, `maskable-icon-512x512.png`.
pub fn icon_file_name(size: u32, maskable: bool) -> String {
    let kind = if maskable { "maskable-icon" } else { "icon" };
    format!("{kind}-{size}x{size}.png")
}

/// Where an icon is in the ZIP.
pub fn icon_zip_path(size: u32, maskable: bool) -> String {
    let folder = if maskable { "icons/maskable" } else { "icons" };
    format!("{folder}/{}", icon_file_name(size, maskable))
}

/// `main`'s `generateManifestIcons`: the manifest's `icons`, as
/// `JSON.stringify(icons, null, 2)` writes them.
pub fn manifest_icons() -> String {
    let standard = PWA_ICON_SIZES.iter().map(|size| (*size, false));
    let maskable = MASKABLE_ICON_SIZES.iter().map(|size| (*size, true));
    let entries: Vec<String> = standard
        .chain(maskable)
        .map(|(size, maskable)| {
            let purpose = if maskable { "maskable" } else { "any" };
            let src = format!(
                "/{}",
                icon_zip_path(size, maskable)
            );
            format!(
                "  {{\n    \"purpose\": \"{purpose}\",\n    \"sizes\": \"{size}x{size}\",\n    \"src\": \"{src}\",\n    \"type\": \"image/png\"\n  }}"
            )
        })
        .collect();
    format!("[\n{}\n]", entries.join(",\n"))
}

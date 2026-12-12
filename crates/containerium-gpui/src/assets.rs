use std::borrow::Cow;

use gpui::AssetSource;
use gpui::Result;
use gpui::SharedString;
use gpui_kit_assets::AllAssets as IconAssets;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../data/icons"]
#[include = "*.svg"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }

        if let Some(file) = Self::get(path) {
            return Ok(Some(file.data));
        }

        if let Some(file) = IconAssets::get(path) {
            return Ok(Some(file.data));
        }

        Ok(None)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut assets: Vec<SharedString> = Self::iter()
            .filter(|p| p.starts_with(path))
            .map(|p| SharedString::from(p.into_owned()))
            .collect();
        assets.extend(
            IconAssets::iter()
                .filter(|p| p.starts_with(path))
                .map(SharedString::from),
        );
        Ok(assets)
    }
}

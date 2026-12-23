use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub struct KitchenAssets;

impl AssetSource for KitchenAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "logo.svg" | "mark.svg" => {
                let source = include_str!("../../../../playground/app/components/k-logo.vue");
                let paths = source.split_once("<g ").expect("logo paths").1.split_once("</g>").unwrap().0;
                let width = if path == "mark.svg" { 40 } else { 226 };
                Ok(Some(Cow::Owned(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="40" viewBox="0 0 {width} 40"><g {paths}</g></svg>"#).into_bytes())))
            }
            "grid.svg" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/grid.svg")))),
            "guides.svg" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/guides.svg")))),
            _ => dokedu_ui::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        dokedu_ui::Assets.list(path)
    }
}

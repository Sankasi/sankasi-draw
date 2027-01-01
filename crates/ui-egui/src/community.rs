//! Community and project links: the URLs About and Home list.
//!
//! Icons are Lucide's (ISC).

use crate::VectorcraftApp;

/// The website, app page and GitHub links as (English label, URL), in that order: the one source
/// About and Home list them from.
pub fn link_urls(app: &mut VectorcraftApp) -> [(&'static str, String); 3] {
    let l = app.session.execute("help.links", &serde_json::json!({})).unwrap_or_default();
    let url = |k: &str| l[k].as_str().unwrap_or("").to_string();
    [(tl!("Sankasi website"), url("website")), (tl!("Draw on GitHub"), url("appPage")), (tl!("Source code on GitHub"), url("github"))]
}

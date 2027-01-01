//! Help → community and project links (the Sankasi community, website, this app's page and its
//! GitHub repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// The app's id on GitHub.
pub const APP_ID: &str = "draw";
pub const COMMUNITY_URL: &str = "https://github.com/Sankasi/sankasi-craft";
pub const WEBSITE_URL: &str = "https://github.com/Sankasi";

/// This app's page on the website.
pub fn app_page_url() -> String {
    github_url()
}

/// This app's source repository.
pub fn github_url() -> String {
    "https://github.com/Sankasi/sankasi-craft".to_string()
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.community", "Sankasi on GitHub", ["Help"], None, "{} → {url} the Sankasi community", always, |_, _| url(COMMUNITY_URL.into())),
        cmd!(query "help.website", "Sankasi website", ["Help"], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.appPage", "Draw on GitHub", ["Help"], None, "{} → {url} this app's page", always, |_, _| url(app_page_url())),
        cmd!(query "help.github", "Draw on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {community, website, appPage, github}", always, |_, _| {
            Ok(json!({ "community": COMMUNITY_URL, "website": WEBSITE_URL, "appPage": app_page_url(), "github": github_url() }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

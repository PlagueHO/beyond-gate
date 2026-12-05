//! Invented website pages served by the existing owner-scoped item fixture.

/// Supplies invented numeric metadata with a deliberately incomplete tooltip body.
pub(crate) fn tooltip(route: &str) -> String {
    let url = reqwest::Url::parse(&format!("{}{route}", super::WEBSITE)).expect("fixture URL");
    let id = url
        .path()
        .strip_prefix("/magic-items/")
        .and_then(|path| path.strip_suffix("/tooltip"))
        .and_then(|id| id.parse::<u64>().ok())
        .expect("fixture numeric ID");
    format!(
        "{}({})",
        super::TOOLTIP_CALLBACK,
        serde_json::json!({
            "Type":"magic-item", "Id":id, "Url":url.as_str(),
            "Tooltip":"<div class='tooltip tooltip-magic-item'><div class='tooltip-header-title'><span>Invented dagger</span></div><div class='tooltip-body' style='background-image: url(https://media.example.invalid/invented.png)'>Incomplete tooltip only.</div></div>"
        })
    )
}

use super::{
    WEBSITE,
    query::{CHOICES, EFFECT_IDS, EQUIPMENT_IDS, MAGIC_IDS, RANGES},
};
use crate::item_catalog::fixture::Scenario;

/// Supplies the observed equipment layout with invented stats and complete passive text.
pub(crate) fn equipment_detail(scenario: Scenario) -> String {
    let canonical = if matches!(scenario, Scenario::DetailIdentity) {
        "900002-other-item"
    } else {
        "900001-invented-item"
    };
    let description = if matches!(scenario, Scenario::DetailUnsafe) {
        "<p>Invented equipment.</p><script>unsupported()</script>".to_owned()
    } else if matches!(scenario, Scenario::DetailLayout | Scenario::Malformed) {
        "<div class='details-container-content-description'>Duplicate</div>".to_owned()
    } else if matches!(scenario, Scenario::DetailResultOversized) {
        format!("<p>{}</p>", "x".repeat(600 * 1024))
    } else {
        "<div class='gear'>Invented equipment stats</div><div class='details-container-content-description-text'><p>Synthetic equipment <strong>detail</strong>.</p><p>Complete second paragraph. <invented-note data-future='yes'>Passive extension</invented-note></p><!-- excluded comment --></div>".to_owned()
    };
    let challenge = if matches!(scenario, Scenario::DetailChallenge | Scenario::Unsupported) {
        "<form id='challenge-form'></form>"
    } else {
        ""
    };
    format!(
        "<!doctype html><html><head><link rel='canonical' href='{WEBSITE}/equipment/{canonical}'></head><body>{challenge}<aside data-ui='one' data-ui='two'>Outside UI</aside><h1 class='page-title'>Invented equipment</h1><div class='details-container details-container-equipment details-container-equipment-900001-invented-item'><div class='details-container-content'><div class='details-container-content-description'>{description}</div><div class='details-container-content-footer'><button>Outside action</button></div></div><div class='details-container-aside'>Outside UI</div></div></body></html>"
    )
}

/// Builds invented item content with outer UI repair and a same-item tracking registration.
pub(crate) fn detail(scenario: Scenario) -> String {
    let canonical = if matches!(scenario, Scenario::DetailIdentity) {
        "900002-other-item"
    } else {
        "900001-invented-dagger"
    };
    let description = if matches!(scenario, Scenario::DetailUnsafe) {
        "<p>Invented description.</p><script>unsupported()</script>".to_owned()
    } else if matches!(scenario, Scenario::DetailLayout | Scenario::Malformed) {
        "<div class='more-info-content'>Duplicate</div>".to_owned()
    } else if matches!(scenario, Scenario::DetailResultOversized) {
        format!("<p>{}</p>", "x".repeat(600 * 1024))
    } else {
        "<p>Synthetic <strong>dagger</strong> description.</p><p>Complete second paragraph. <invented-note data-future='yes'>Passive extension</invented-note> <a href='/sources/example'>Passive link</a></p></p><!-- excluded comment -->".to_owned()
    };
    let challenge = if matches!(scenario, Scenario::DetailChallenge | Scenario::Unsupported) {
        "<form id='challenge-form'></form>"
    } else {
        ""
    };
    format!(
        "<!doctype html><html><head><link rel='canonical' href='{WEBSITE}/magic-items/{canonical}'></head><body>{challenge}<aside data-ui='one' data-ui='two'>Outside UI</aside><h1 class='page-title'>Invented dagger</h1><div class='item-details 900001-invented-dagger-details'><div class='more-info'><div class='detail-content'><div class='more-info-content'>{description}</div><script>window.cobaltVcmList = window.cobaltVcmList || []; window.cobaltVcmList.push({{type:112130694, id:900001}});</script></div></div></div><aside>Outside UI</aside></body></html>"
    )
}

/// Escapes invented attribute values without copying account or source data.
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('\'', "&#39;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

/// Returns only synthetic fixed form options and displayed listing metadata.
pub(crate) fn page(scenario: Scenario, route: &str) -> String {
    if matches!(scenario, Scenario::Malformed) {
        return "<main>Unknown listing</main>".to_owned();
    }
    if matches!(scenario, Scenario::Unsupported) {
        return "<form id='challenge-form'></form>".to_owned();
    }
    let url = reqwest::Url::parse(&format!("{WEBSITE}{route}")).expect("synthetic fixed URL");
    let homebrew = url.path() == "/homebrew/magic-items";
    let magic = homebrew || url.path() == "/magic-items";
    let page = url
        .query_pairs()
        .find(|(k, _)| k == "page")
        .and_then(|(_, v)| v.parse::<u32>().ok())
        .expect("validated page");
    let values = |key: &str| -> Vec<String> {
        if matches!(scenario, Scenario::BadFilterMetadata) {
            return vec![];
        }
        url.query_pairs()
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned())
            .collect()
    };
    let mut html = format!("<form action='{}' method='get'>", url.path());
    html.push_str(&format!(
        "<input type='text' name='filter-search' value='{}'>",
        escape(&values("filter-search").first().cloned().unwrap_or_default())
    ));
    let mappings: &[(&str, &str, &str)] = if magic { &MAGIC_IDS } else { &EQUIPMENT_IDS };
    for (_, _, key) in mappings {
        if homebrew && matches!(*key, "filter-source" | "filter-source-category") {
            continue;
        }
        if *key == "filter-type" || *key == "filter-magic-bonus" {
            let options: &[u32] = if *key == "filter-type" {
                &[0, 1, 3, 4, 5, 6, 7, 8, 9, 10]
            } else {
                &[1, 2, 3]
            };
            for option in options {
                let checked = if (*key == "filter-type" && *option == 0)
                    || (*key != "filter-type" && values(key).contains(&option.to_string()))
                {
                    "checked"
                } else {
                    ""
                };
                html.push_str(&format!(
                    "<input type='checkbox' name='{key}' value='{option}' {checked}>"
                ));
            }
        } else {
            html.push_str(&format!(
                "<select name='{key}' multiple><option value=''></option>"
            ));
            for option in [1, 2, 3, 7, 9, 10, 44, 51, 197, 312, 2618844] {
                let selected = if values(key).contains(&option.to_string()) {
                    "selected"
                } else {
                    ""
                };
                html.push_str(&format!(
                    "<option value='{option}' {selected}>Invented option</option>"
                ));
            }
            html.push_str("</select>");
        }
    }
    if magic {
        for (_, _, key) in EFFECT_IDS {
            let (binding, options): (&str, &[u32]) = if key == "filter-effect-type" {
                ("types", &[1, 2, 6])
            } else {
                ("subtypes", &[51, 197, 312])
            };
            html.push_str(&format!(
                "<div data-select='{binding}'><select name='{key}'><option value=''></option>"
            ));
            for option in options {
                let selected = if values(key).contains(&option.to_string()) {
                    "selected"
                } else {
                    ""
                };
                html.push_str(&format!(
                    "<option value='{option}' {selected}>Invented effect</option>"
                ));
            }
            html.push_str("</select></div>");
        }
        for (_, _, key) in CHOICES {
            if homebrew && key == "filter-partnered-content" {
                continue;
            }
            let requested = values(key).first().cloned().unwrap_or_else(|| {
                if key == "filter-partnered-content" {
                    "f".to_owned()
                } else {
                    String::new()
                }
            });
            html.push_str(&format!("<select name='{key}'>"));
            for value in ["", "t", "f"] {
                let selected = if value == requested { "selected" } else { "" };
                html.push_str(&format!(
                    "<option value='{value}' {selected}>Invented choice</option>"
                ));
            }
            html.push_str("</select>");
        }
    } else {
        for (_, _, key) in RANGES {
            html.push_str(&format!(
                "<input type='number' name='{key}' value='{}'>",
                escape(&values(key).first().cloned().unwrap_or_default())
            ));
        }
    }
    if homebrew {
        html.push_str("<input type='text' name='filter-author' value=''><input type='hidden' name='filter-author-previous' value=''><input type='hidden' name='filter-author-symbol' value=''><input type='text' name='filter-rating' value=''>");
    }
    html.push_str("</form>");
    if magic {
        html.push_str(
            r#"<script>var data = [[{"id":51,"type":2,"name":"Invented ember"},{"id":197,"type":6,"name":"Invented ward"},{"id":312,"type":1,"name":"Invented bonus"}]]; Waterdeep.Subtypes.initialize(subTypeJSON = data);</script>"#,
        );
    }
    html.push_str(if magic {
        "<ul class='listing listing-rpgmagic-item rpgmagic-item-listing'>"
    } else {
        "<ul class='listing listing-igear igear-listing'>"
    });
    let empty = page == 3
        || matches!(scenario, Scenario::Empty)
        || values("filter-search")
            .first()
            .is_some_and(|name| name.eq_ignore_ascii_case("absent"));
    if empty {
        html.push_str("<li class='alert no-results'>Invented empty state</li>");
    } else {
        let id = if homebrew { 900100 } else { 900000 } + page;
        let row = if magic {
            let name =
                if values("filter-search").first().map(String::as_str) == Some("Invented dagger") {
                    "Invented dagger"
                } else {
                    "Invented item"
                };
            let item_type = if values("filter-type").contains(&"1".to_owned()) {
                "Armor"
            } else {
                "Weapon"
            };
            if homebrew {
                format!(
                    "<li><div class='list-row list-row-magic-item list-row-magic-item-homebrew' data-type='magic-items' data-slug='{id}-invented-dagger'><div class='list-row-name-primary-text'><a class='link' href='/magic-items/{id}-invented-dagger'>{name}</a></div><div class='list-row-name-secondary-text'>Rare &#8226; {item_type} &#8226; Dagger</div><div class='list-row-attunement-primary-text'>Required</div><div class='list-row-col-author'>Excluded author</div></div></li>"
                )
            } else {
                format!(
                    "<div class='info' data-slug='{id}-invented-dagger'><div class='item-name'><span class='name'><a class='link' href='/magic-items/{id}-invented-dagger'>{name}</a></span><span class='rarity'>Rare</span></div><div class='item-type'><span class='type'>{item_type}</span></div><span class='requires-attunement'>Required</span><div class='notes'><span>Invented bonus &amp; versatile</span></div></div>"
                )
            }
        } else {
            let name =
                if values("filter-search").first().map(String::as_str) == Some("Invented dagger") {
                    "Invented dagger"
                } else {
                    "Invented item"
                };
            format!(
                "<li><div class='list-row-equipment'><span class='list-row-name-primary-text'><a class='link' href='/equipment/{id}-invented-item'>{name}</a></span><span class='list-row-col-cost'>2 GP</span><span class='list-row-col-weight'>2 lbs</span><div class='notes'>Excluded synthetic rules</div></div></li>"
            )
        };
        html.push_str(&row);
        if matches!(scenario, Scenario::Duplicate) {
            html.push_str(&row);
        }
        if matches!(scenario, Scenario::Incomplete) {
            html.push_str("<li>Malformed unselected row</li>");
        }
        if matches!(scenario, Scenario::SearchTooMany) {
            for _ in 0..100 {
                html.push_str(&row);
            }
        }
    }
    html.push_str("</ul>");
    if !empty {
        html.push_str(&format!(
            "<ul class='b-pagination-list'><li class='b-pagination-item active'>{page}</li>"
        ));
        if page == 1 {
            let mut next = url.clone();
            let retained: Vec<_> = url
                .query_pairs()
                .filter(|(key, _)| key != "page")
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            next.set_query(None);
            next.query_pairs_mut()
                .extend_pairs(retained)
                .append_pair("page", "2");
            html.push_str(&format!(
                "<li><a rel='next' href='{}'>Next</a></li>",
                escape(next.as_str())
            ));
        }
        html.push_str("</ul>");
    }
    html
}

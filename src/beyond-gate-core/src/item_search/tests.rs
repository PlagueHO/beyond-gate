//! Synthetic query and parser contracts without account or website requests.

use super::{EquipmentSearchQuery, MagicItemSearchQuery, SearchError, WEBSITE, website};
use serde_json::json;

/// Reads one homebrew page and uses its public identity hints for fresh selected detail.
#[tokio::test]
async fn homebrew_list_and_selected_detail() {
    use super::query::HomebrewFilter;
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    let query = MagicItemSearchQuery {
        homebrew: HomebrewFilter::Only,
        name: Some("Invented dagger".into()),
        type_ids: vec![9],
        rarity_ids: vec![2],
        tag_ids: vec![7],
        magic_bonuses: vec![1],
        weapon_subtype_ids: vec![9],
        armor_subtype_ids: vec![1],
        condition_ids: vec![1],
        attached_spell_ids: vec![2618844],
        effect_type_id: Some(1),
        effect_subtype_id: Some(312),
        attunement: super::query::PartneredContent::Yes,
        charges: super::query::PartneredContent::Yes,
        ..Default::default()
    };
    let listed = super::magic_items(&session, &query)
        .await
        .expect("homebrew list");
    assert_eq!(listed["entries"][0]["id"], "900101");
    assert_eq!(listed["entries"][0]["type"], "Weapon");
    assert_eq!(listed["entries"][0]["rarity"], "Rare");
    assert_eq!(listed["entries"][0]["attunement"], "Required");
    assert_eq!(listed["entries"][0]["notes"], "");
    assert_eq!(listed["pagination"]["next_page"], 2);
    assert_eq!(listed["filters"]["homebrew"], "only");
    assert!(listed["filters"].get("partnered_content").is_none());
    assert!(!listed.to_string().contains("Excluded author"));
    let path = super::hints::magic_path(&session).expect("separate hints");
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("hint file")).expect("index");
    assert_eq!(
        saved,
        json!({"entries":[{"id":"900101","slug":"900101-invented-dagger"}]})
    );
    assert!(
        !super::hints::path(&session)
            .expect("equipment index")
            .exists()
    );
    let shown = super::show_magic_item(&session, "900101")
        .await
        .expect("indexed detail");
    assert_eq!(shown["source_url"], listed["entries"][0]["source_url"]);
    assert_eq!(shown["id"], "900101");
    assert!(
        shown["raw"]["description_html"]
            .as_str()
            .expect("description")
            .contains("Complete second paragraph")
    );
    assert_eq!(fixture::routes(&session).len(), 2);
    assert_eq!(
        fixture::routes(&session)[1],
        "/magic-items/900101-invented-dagger"
    );
    assert_eq!(
        shown,
        super::show_magic_item(&session, "900101-invented-dagger")
            .await
            .expect("full slug")
    );
    let next = super::magic_items(&session, &MagicItemSearchQuery { page: 2, ..query })
        .await
        .expect("next explicit page");
    assert_eq!(next["entries"][0]["id"], "900102");
    assert_eq!(next["pagination"]["next_page"], serde_json::Value::Null);
    assert!(matches!(
        super::hints::load(&path, "900101"),
        Err(SearchError::MissingHint)
    ));
    let empty = super::magic_items(
        &session,
        &MagicItemSearchQuery {
            homebrew: HomebrewFilter::Only,
            name: Some("absent".into()),
            ..Default::default()
        },
    )
    .await
    .expect("no matches");
    assert_eq!(empty["entries"], json!([]));
    assert_eq!(empty["pagination"]["next_page"], serde_json::Value::Null);
    assert!(matches!(
        super::hints::load(&path, "900102"),
        Err(SearchError::MissingHint)
    ));
    std::fs::write(&path, b"{malformed").expect("poisoned index");
    let requests = fixture::routes(&session).len();
    assert!(matches!(
        super::show_magic_item(&session, "900101").await,
        Err(SearchError::InvalidHints)
    ));
    assert_eq!(fixture::routes(&session).len(), requests);
}

/// Rejects unsupported homebrew selectors before reads and preserves fresh denial checks.
#[tokio::test]
async fn homebrew_rejections_and_hint_failures() {
    use super::query::HomebrewFilter;
    use crate::item_catalog::fixture::{self, Scenario};
    for fields in [
        json!({"homebrew":"include"}),
        json!({"homebrew":null}),
        json!({"homebrew":true}),
        json!({"homebrew":"ONLY"}),
    ] {
        assert!(serde_json::from_value::<MagicItemSearchQuery>(fields).is_err());
    }
    for fields in [
        json!({"homebrew":"only","source_ids":[7]}),
        json!({"homebrew":"only","source_category_ids":[1]}),
        json!({"homebrew":"only","partnered_content":"no"}),
        json!({"homebrew":"only","partnered_content":"any"}),
    ] {
        let query = serde_json::from_value::<MagicItemSearchQuery>(fields).expect("typed input");
        let session = fixture::session(Scenario::Normal).expect("owned fixture");
        assert!(matches!(
            super::magic_items(&session, &query).await,
            Err(SearchError::UnsupportedFilter)
        ));
        assert!(fixture::routes(&session).is_empty());
    }
    for scenario in [
        Scenario::Denied,
        Scenario::Rejected,
        Scenario::Expired,
        Scenario::DetailIdentity,
        Scenario::DetailUnsafe,
    ] {
        let session = fixture::session(scenario).expect("failure fixture");
        let path = super::hints::magic_path(&session).expect("hint path");
        super::hints::save(
            &path,
            &json!({"entries":[{"id":"900101","slug":"900101-invented-dagger"}]}),
        )
        .expect("public hint");
        assert!(super::show_magic_item(&session, "900101").await.is_err());
        assert!(fixture::routes(&session).len() <= 1);
        assert!(
            super::show_magic_item(&session, "900101-invented-dagger")
                .await
                .is_err()
        );
    }
    let query = MagicItemSearchQuery {
        homebrew: HomebrewFilter::Only,
        ..Default::default()
    };
    let session = fixture::session(Scenario::Denied).expect("denied fixture");
    assert!(super::magic_items(&session, &query).await.is_err());
    assert!(
        !super::hints::magic_path(&session)
            .expect("hint path")
            .exists()
    );
    let session = fixture::session(Scenario::Normal).expect("write failure fixture");
    let path = super::hints::magic_path(&session).expect("hint path");
    std::fs::create_dir(&path).expect("block index");
    let result = super::magic_items(&session, &query).await;
    std::fs::remove_dir(&path).expect("remove owned empty directory");
    assert!(matches!(result, Err(SearchError::HintWrite(_))));
}

/// Checks homebrew page identities, filter echoes, all rows, and same-catalog pagination.
#[test]
fn homebrew_page_contract() {
    use super::query::{self, HomebrewFilter};
    use crate::item_catalog::fixture::Scenario;
    let query = MagicItemSearchQuery {
        homebrew: HomebrewFilter::Only,
        name: Some("Invented dagger".into()),
        type_ids: vec![9],
        ..Default::default()
    };
    let url = query.url(WEBSITE).expect("fixed URL");
    assert!(query::allowed_url(&url));
    assert!(!query::allowed_url(
        &reqwest::Url::parse(&format!("{url}&filter-source=7")).expect("URL")
    ));
    assert!(!query::allowed_url(
        &reqwest::Url::parse(&format!("{url}&filter-author=x")).expect("URL")
    ));
    let route = format!("{}?{}", url.path(), url.query().expect("query"));
    let body = super::fixture::page(Scenario::Normal, &route);
    let no_subtype = body.replace("Rare &#8226; Weapon &#8226; Dagger", "Rare &#8226; Weapon");
    let listed = website::list(
        no_subtype.as_bytes(),
        &url,
        query.filters().expect("filters"),
    )
    .expect("homebrew row without subtype");
    assert_eq!(listed["entries"][0]["rarity"], "Rare");
    assert_eq!(listed["entries"][0]["type"], "Weapon");
    for changed in [
        body.replace("data-slug='900101-invented-dagger'", ""),
        body.replace("data-type='magic-items'", "data-type='equipment'"),
        body.replace(
            "href='/magic-items/900101-invented-dagger'",
            "href='/homebrew/magic-items/900101-invented-dagger'",
        ),
        body.replace(
            "Rare &#8226; Weapon &#8226; Dagger",
            "Rare &#8226; Armor &#8226; Dagger",
        ),
        body.replace("Rare &#8226; Weapon &#8226; Dagger", "Rare"),
        body.replace("Rare &#8226; Weapon &#8226; Dagger", " &#8226; Weapon"),
        body.replace("Rare &#8226; Weapon &#8226; Dagger", "Rare &#8226; "),
        body.replace(
            "Rare &#8226; Weapon &#8226; Dagger",
            "Rare &#8226; Weapon &#8226; Dagger &#8226; extra",
        ),
        body.replace(
            "name='filter-author' value=''",
            "name='filter-author' value='unexpected'",
        ),
        body.replace(
            "href='https://www.dndbeyond.com/homebrew/magic-items",
            "href='https://www.dndbeyond.com/magic-items",
        ),
        body.replace(
            "name='filter-search' value='Invented dagger'",
            "name='filter-search' value='different'",
        ),
    ] {
        assert!(
            website::list(changed.as_bytes(), &url, query.filters().expect("filters")).is_err()
        );
    }
    for scenario in [
        Scenario::Duplicate,
        Scenario::Incomplete,
        Scenario::SearchTooMany,
    ] {
        assert!(
            website::list(
                super::fixture::page(scenario, &route).as_bytes(),
                &url,
                query.filters().expect("filters")
            )
            .is_err()
        );
    }
}

/// Checks equipment's complete selected subtree and rejects original malformed or active content.
#[test]
fn checked_equipment_description() {
    use crate::item_catalog::fixture::Scenario;
    let body = super::fixture::equipment_detail(Scenario::Normal);
    let value =
        website::show(body.as_bytes(), "900001-invented-item", false).expect("equipment detail");
    assert_eq!(value["id"], "900001");
    assert!(
        value["raw"]["description_html"]
            .as_str()
            .expect("HTML")
            .contains("Complete second paragraph")
    );
    assert!(
        value["raw"]["description_html"]
            .as_str()
            .expect("HTML")
            .contains("Invented equipment stats")
    );
    assert!(!value.to_string().contains("Outside"));
    assert!(!value.to_string().contains("excluded comment"));
    for scenario in [
        Scenario::DetailIdentity,
        Scenario::DetailChallenge,
        Scenario::DetailUnsafe,
        Scenario::DetailLayout,
    ] {
        assert!(
            website::show(
                super::fixture::equipment_detail(scenario).as_bytes(),
                "900001-invented-item",
                false
            )
            .is_err()
        );
    }
    for changed in [
        body.replace("</strong>", "</b>"),
        body.replace(
            "details-container-equipment-900001",
            "details-container-equipment-900002",
        ),
        body.replace(
            "<p>Synthetic",
            "<p data-item='one' data-item='two'>Synthetic",
        ),
        body.replace("Complete second paragraph.", "<input>"),
        body.replace(
            "Complete second paragraph.",
            "<a href='javascript:run()'>Active</a>",
        ),
        body.replace(
            "details-container details-container-equipment",
            "details-container' class='details-container-equipment",
        ),
        body.replace("rel='canonical'", "rel='canonical' rel='alternate'"),
    ] {
        assert!(website::show(changed.as_bytes(), "900001-invented-item", false).is_err());
    }
}

/// Uses checked last-result hints without API requests, stale access grants, or automatic fallback.
#[tokio::test]
async fn equipment_list_to_numeric_show() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    assert!(matches!(
        super::show_equipment(&session, "900001").await,
        Err(SearchError::MissingHint)
    ));
    assert!(fixture::routes(&session).is_empty());
    let listed = super::equipment(&session, &EquipmentSearchQuery::default())
        .await
        .expect("list");
    let id = listed["entries"][0]["id"].as_str().expect("numeric ID");
    let shown = super::show_equipment(&session, id)
        .await
        .expect("numeric show");
    assert_eq!(shown["id"], id);
    assert_eq!(shown["slug"], listed["entries"][0]["slug"]);
    assert_eq!(shown["source_url"], listed["entries"][0]["source_url"]);
    assert_eq!(fixture::routes(&session).len(), 2);
    assert!(
        !fixture::routes(&session)
            .iter()
            .any(|route| route.contains("game-data")
                || route.contains("tooltip")
                || route.contains("config"))
    );
    super::equipment(
        &session,
        &EquipmentSearchQuery {
            page: 2,
            ..Default::default()
        },
    )
    .await
    .expect("replacement list");
    assert!(matches!(
        super::show_equipment(&session, id).await,
        Err(SearchError::MissingHint)
    ));
    let full = super::show_equipment(&session, "900001-invented-item")
        .await
        .expect("stateless slug");
    assert_eq!(shown, full);
    let path = super::hints::path(&session).expect("owned hint path");
    std::fs::write(&path, b"{malformed").expect("poisoned synthetic hints");
    let requests = fixture::routes(&session).len();
    assert!(matches!(
        super::show_equipment(&session, id).await,
        Err(SearchError::InvalidHints)
    ));
    assert_eq!(fixture::routes(&session).len(), requests);
    for scenario in [
        Scenario::Denied,
        Scenario::Rejected,
        Scenario::Expired,
        Scenario::DetailIdentity,
        Scenario::DetailUnsafe,
    ] {
        let session = fixture::session(scenario).expect("owned failure fixture");
        super::hints::save(&super::hints::path(&session).expect("hint path"), &listed)
            .expect("public hint");
        assert!(super::show_equipment(&session, id).await.is_err());
    }
}

/// Fails a validated list explicitly when its public hint index cannot be replaced.
#[tokio::test]
async fn equipment_list_reports_hint_write_failure() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    let path = super::hints::path(&session).expect("owned hint path");
    std::fs::create_dir(&path).expect("block the synthetic file destination");
    let result = super::equipment(&session, &EquipmentSearchQuery::default()).await;
    std::fs::remove_dir(&path).expect("remove only the owned empty directory");
    assert!(matches!(result, Err(SearchError::HintWrite(_))));
    assert_eq!(fixture::routes(&session).len(), 1);
}

/// Preserves complete passive detail while rejecting ambiguity, identity changes, and active content.
#[test]
fn checked_magic_description() {
    use crate::item_catalog::fixture::Scenario;
    let body = super::fixture::detail(Scenario::Normal);
    let value =
        website::show(body.as_bytes(), "900001-invented-dagger", true).expect("checked detail");
    assert_eq!(value["id"], "900001");
    let description = value["raw"]["description_html"]
        .as_str()
        .expect("description");
    assert!(description.contains("Complete second paragraph"));
    assert!(description.contains("<invented-note data-future=\"yes\">"));
    assert!(!value.to_string().contains("excluded comment"));
    assert!(!value.to_string().contains("Outside UI"));
    assert!(!value.to_string().contains("cobaltVcmList"));
    assert!(!value.to_string().contains("<script"));
    for scenario in [
        Scenario::DetailIdentity,
        Scenario::DetailUnsafe,
        Scenario::DetailLayout,
        Scenario::DetailChallenge,
    ] {
        assert!(
            website::show(
                super::fixture::detail(scenario).as_bytes(),
                "900001-invented-dagger",
                true
            )
            .is_err()
        );
    }

    for unsafe_html in [
        "<iframe></iframe>",
        "<input>",
        "<button>Action</button>",
        "<p onclick='run()'>Active</p>",
        "<a href='javascript:run()'>Active</a>",
        "<a href='java&#10;script:run()'>Active</a>",
        "<div class='login'>Protected</div>",
    ] {
        assert!(
            website::show(
                body.replace("Complete second paragraph.", unsafe_html)
                    .as_bytes(),
                "900001-invented-dagger",
                true
            )
            .is_err()
        );
    }
    for malformed in [
        body.replace("class='detail-content'", "class='unknown'"),
        body.replace("</strong>", "</b>"),
        body.replace("Invented dagger</h1>", "</h1>"),
        body.replace(
            "<p>Synthetic",
            "<div class='more-info-content'></div><p>Synthetic",
        ),
    ] {
        assert!(website::show(malformed.as_bytes(), "900001-invented-dagger", true).is_err());
    }
    let deep = format!("{}Synthetic{}", "<div>".repeat(260), "</div>".repeat(260));
    assert!(matches!(
        website::show(
            body.replace("Complete second paragraph.", &deep).as_bytes(),
            "900001-invented-dagger",
            true
        ),
        Err(SearchError::LimitExceeded)
    ));
    assert!(website::show(&[0xff], "900001-invented-dagger", true).is_err());
}

/// Accepts outer page repairs but rejects original item repairs and unverified bookkeeping.
#[test]
fn magic_detail_source_boundaries() {
    use crate::item_catalog::fixture::Scenario;
    let body = super::fixture::detail(Scenario::Normal);
    assert!(!scraper::Html::parse_document(&body).errors.is_empty());
    assert!(website::show(body.as_bytes(), "900001-invented-dagger", true).is_ok());
    assert!(matches!(
        website::show(
            body.replace("</strong>", "</b>").as_bytes(),
            "900001-invented-dagger",
            true,
        ),
        Err(SearchError::InvalidDetailMarkup)
    ));
    for changed in [
        body.replace("rel='canonical'", "rel='canonical' rel='alternate'"),
        body.replace(
            "class='item-details 900001-invented-dagger-details'",
            "class='item-details 900001-invented-dagger-details' class='other'",
        ),
        body.replace("id:900001", "id:900002"),
        body.replace("type:112130694", "type:1118725998"),
        body.replace("id:900001});", "id:900001}); unsupported();"),
        body.replace(
            "<script>",
            "<script src='https://example.invalid/script.js'>",
        ),
        body.replace("<script>", "<script onload='unsupported()'>"),
        body.replace("<script>", "<script type='application/json'>"),
        body.replace("</script>", "</script><script>unsupported()</script>"),
        body.replace(
            "class='detail-content'",
            "class='detail-content' class='detail-content'",
        ),
        body.replace("</strong>", "</b>"),
        body.replace(
            "<p>Synthetic",
            "<p data-item='one' data-item='two'>Synthetic",
        ),
        body.replace("</div><aside>Outside UI", "<aside>Outside UI"),
    ] {
        assert!(
            website::show(changed.as_bytes(), "900001-invented-dagger", true).is_err(),
            "changed item markup or bookkeeping must fail"
        );
    }
    let outside_script = body.replace(
        "<aside>Outside UI",
        "<script>const unused = \"<div class='item-details'>\";</script><aside>Outside UI",
    );
    assert!(website::show(outside_script.as_bytes(), "900001-invented-dagger", true).is_ok());
}

/// Accepts only the empty-paragraph repair, preserving text and rejecting other malformed markup.
#[test]
fn magic_detail_empty_paragraph_repair_is_narrow() {
    use crate::item_catalog::fixture::Scenario;
    let body = super::fixture::detail(Scenario::Normal);
    let value = website::show(body.as_bytes(), "900001-invented-dagger", true)
        .expect("empty paragraph repair");
    let description = value["raw"]["description_html"]
        .as_str()
        .expect("description");
    assert!(description.contains("Complete second paragraph."));
    assert!(description.contains("<p></p>"));
    for changed in [
        body.replace("</p><!--", "</p extra='invalid'><!--"),
        body.replace("</p><!--", "</p></li><!--"),
        body.replace("</strong>", "</b>"),
    ] {
        assert!(matches!(
            website::show(changed.as_bytes(), "900001-invented-dagger", true),
            Err(SearchError::InvalidDetailMarkup)
        ));
    }
    let equipment = super::fixture::equipment_detail(Scenario::Normal).replace("</p>", "</p></p>");
    assert!(website::show(equipment.as_bytes(), "900001-invented-item", false).is_err());
}

/// Validates keys before sessions and makes exactly one cookie detail request without API reads.
#[tokio::test]
async fn magic_detail_request_contract() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    for slug in [
        "0900001",
        "7:18",
        "01-item",
        "0-item",
        "1-Upper",
        "1-a--b",
        "1-a/",
        "https://www.dndbeyond.com/magic-items/1-a",
        " 1-a",
    ] {
        assert!(matches!(
            super::show_magic_item(&session, slug).await,
            Err(SearchError::InvalidInput)
        ));
    }

    assert!(fixture::routes(&session).is_empty());
}

/// Checks numeric list-to-show without substituting tooltip text or scanning later pages.
#[tokio::test]
async fn numeric_magic_detail_request_contract() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    let value = super::show_magic_item(&session, "900001")
        .await
        .expect("numeric detail");
    assert_eq!(value["id"], "900001");
    assert_eq!(value["slug"], "900001-invented-dagger");
    assert!(
        value["raw"]["description_html"]
            .as_str()
            .expect("description")
            .contains("Complete second paragraph")
    );
    assert!(!value.to_string().contains("Incomplete tooltip"));
    let routes = fixture::routes(&session);
    assert_eq!(routes.len(), 3);
    assert!(routes[0].starts_with("/magic-items/900001/tooltip?callback="));
    assert!(routes[1].starts_with("/magic-items?"));
    let lookup = reqwest::Url::parse(&format!("{WEBSITE}{}", routes[1])).expect("lookup URL");
    assert!(
        lookup
            .query_pairs()
            .any(|(key, value)| key == "filter-search" && value == "Invented dagger")
    );
    assert!(
        lookup
            .query_pairs()
            .any(|(key, value)| key == "filter-partnered-content" && value.is_empty())
    );
    assert_eq!(routes[2], "/magic-items/900001-invented-dagger");
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    assert!(matches!(
        super::show_magic_item(&session, "900002").await,
        Err(SearchError::MissingLookup)
    ));
    assert_eq!(fixture::routes(&session).len(), 2);
    let session = fixture::session(Scenario::Denied).expect("owned fixture");
    assert!(matches!(
        super::show_magic_item(&session, "900001").await,
        Err(SearchError::TooltipRead(_))
    ));
    assert_eq!(fixture::routes(&session).len(), 1);
    let session = fixture::session(Scenario::LookupDenied).expect("owned fixture");
    let error = super::show_magic_item(&session, "900001")
        .await
        .expect_err("lookup denial");
    assert!(std::error::Error::source(&error).is_some());
    assert!(matches!(error, SearchError::LookupRead(_)));
    assert!(
        error
            .to_string()
            .starts_with("magic item lookup page read failed: ")
    );
    assert_eq!(fixture::routes(&session).len(), 2);
    for scenario in [
        Scenario::Denied,
        Scenario::Rejected,
        Scenario::Expired,
        Scenario::Oversized,
    ] {
        let session = fixture::session(scenario).expect("owned fixture");
        assert!(super::show_magic_item(&session, "900001").await.is_err());
        assert!(fixture::routes(&session).len() <= 1);
    }
}

/// Selects the exact ID even when another row has the same name and appears first.
#[test]
fn numeric_lookup_does_not_join_names() {
    use crate::item_catalog::fixture::Scenario;
    let query = MagicItemSearchQuery {
        name: Some("Invented dagger".into()),
        ..Default::default()
    };
    let url = query.url(WEBSITE).expect("listing");
    let route = format!("{}?{}", url.path(), url.query().expect("query"));
    let body = super::fixture::page(Scenario::Duplicate, &route).replacen(
        "900001-invented-dagger",
        "900002-invented-dagger",
        2,
    );
    let value = website::list(body.as_bytes(), &url, query.filters().expect("filters"))
        .expect("distinct IDs with equal names");
    let entries = value["entries"].as_array().expect("entries");
    assert_eq!(entries[0]["id"], "900002");
    assert_eq!(entries[0]["name"], entries[1]["name"]);
    assert_eq!(
        super::lookup_url(entries, "900001")
            .expect("exact ID")
            .as_str(),
        format!("{WEBSITE}/magic-items/900001-invented-dagger")
    );
    assert!(matches!(
        super::lookup_url(entries, "900003"),
        Err(SearchError::MissingLookup)
    ));
}

/// Rejects wrong identity, callbacks, routes, malformed or active metadata, and oversized names.
#[test]
fn numeric_tooltip_metadata_contract() {
    let route = format!(
        "/magic-items/900001/tooltip?callback={}",
        super::TOOLTIP_CALLBACK
    );
    let body = super::fixture::tooltip(&route);
    for suffix in ["", ";"] {
        assert_eq!(
            super::tooltip::name(format!("{body}{suffix}").as_bytes(), "900001").expect("name"),
            "Invented dagger"
        );
    }
    for bad in [
        body.replace("\"Id\":900001", "\"Id\":900002"),
        body.replace("\"Type\":\"magic-item\"", "\"Type\":\"spell\""),
        body.replace("/900001/tooltip", "/900002/tooltip"),
        body.replace("www.dndbeyond.com", "unapproved.invalid"),
        body.replace(super::TOOLTIP_CALLBACK, "execute"),
        body.replace("</span>", "</b>"),
        body.replace("Invented dagger", "<script>execute()</script>"),
        body.replace(
            "<span>Invented dagger</span>",
            "<span style='background-image: url(https://example.invalid/image)'>Invented dagger</span>",
        ),
        body.replace(
            "<span>Invented dagger</span>",
            "<span onclick='execute()'>Invented dagger</span>",
        ),
        body.replace(
            "<span>Invented dagger</span>",
            "<b><p>Invented dagger</b></p>",
        ),
        body.replace(
            "class='tooltip tooltip-magic-item'",
            "class='tooltip tooltip-magic-item' class='other'",
        ),
        body.replace("Invented dagger", ""),
        body.replace("Invented dagger", &"a".repeat(257)),
        body.replace(
            "<span>Invented dagger</span>",
            "<span>Invented dagger</span><div class='tooltip-header-title'>Ambiguous</div>",
        ),
        format!("{body};execute()"),
    ] {
        assert!(super::tooltip::name(bad.as_bytes(), "900001").is_err());
    }

    for id in ["0", "01", "+1", "1 ", "18446744073709551616", "7:18"] {
        assert!(super::validate_magic_item_key(id).is_err());
    }
}

/// Ignores unused tooltip body styling and repairs while keeping the original title strict.
#[test]
fn numeric_tooltip_uses_only_checked_title() {
    let route = format!(
        "/magic-items/900001/tooltip?callback={}",
        super::TOOLTIP_CALLBACK
    );
    let body = super::fixture::tooltip(&route);
    for body in [
        body.clone(),
        body.replace("Incomplete tooltip only.", "<p><b>Unused body</p></b>"),
    ] {
        assert_eq!(
            super::tooltip::name(body.as_bytes(), "900001").expect("checked title"),
            "Invented dagger"
        );
    }
    let oversized = body.replace("Incomplete tooltip only.", &"x".repeat(1024 * 1024));
    assert!(matches!(
        super::tooltip::name(oversized.as_bytes(), "900001"),
        Err(SearchError::LimitExceeded)
    ));
}

/// Keeps full-slug show at one cookie detail request and preserves its failures.
#[tokio::test]
async fn full_slug_magic_detail_request_contract() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    assert!(fixture::routes(&session).is_empty());
    let value = super::show_magic_item(&session, "900001-invented-dagger")
        .await
        .expect("detail");
    assert_eq!(value["slug"], "900001-invented-dagger");
    assert_eq!(
        fixture::routes(&session),
        ["/magic-items/900001-invented-dagger"]
    );
    for scenario in [
        Scenario::Denied,
        Scenario::Rejected,
        Scenario::Expired,
        Scenario::Malformed,
        Scenario::DetailIdentity,
        Scenario::DetailUnsafe,
        Scenario::DetailChallenge,
        Scenario::Oversized,
    ] {
        let session = fixture::session(scenario).expect("owned fixture");
        assert!(
            super::show_magic_item(&session, "900001-invented-dagger")
                .await
                .is_err()
        );
        assert!(fixture::routes(&session).len() <= 1);
    }
    let session = fixture::session(Scenario::Normal).expect("owned fixture");
    assert!(matches!(
        super::show_magic_item(&session, "900002-missing").await,
        Err(SearchError::MissingRecord)
    ));
    assert_eq!(fixture::routes(&session), ["/magic-items/900002-missing"]);
    let session = fixture::session(Scenario::DetailResultOversized).expect("owned fixture");
    assert!(matches!(
        super::show_magic_item(&session, "900001-invented-dagger").await,
        Err(SearchError::LimitExceeded)
    ));
    assert_eq!(
        fixture::routes(&session),
        ["/magic-items/900001-invented-dagger"]
    );
}

/// Includes stalled session validation in the bounded magic detail deadline.
#[tokio::test(start_paused = true)]
async fn stalled_magic_detail_deadline() {
    use crate::auth::session::fixture::{self, Scenario};
    for key in ["900001-invented-dagger", "900001"] {
        let session = fixture::session(Scenario::Waiting).expect("owned session");
        let start = tokio::time::Instant::now();
        assert!(matches!(
            super::show_magic_item(&session, key).await,
            Err(SearchError::TimedOut | SearchError::SessionRead(_))
        ));
        assert!(start.elapsed() <= std::time::Duration::from_secs(60));
    }
}

/// Checks strict pre-session bounds and omission defaults.
#[test]
fn query_bounds_and_defaults() {
    let q = MagicItemSearchQuery::default();
    assert!(q.validate().is_ok());
    assert!(
        q.url(WEBSITE)
            .expect("fixed URL")
            .query_pairs()
            .any(|(k, v)| k == "filter-partnered-content" && v == "f")
    );
    for value in [
        json!({"name":null}),
        json!({"page":null}),
        json!({"unknown":1}),
        json!({"charges":null}),
        json!({"type_ids":null}),
    ] {
        assert!(serde_json::from_value::<MagicItemSearchQuery>(value).is_err());
    }
    for value in [
        json!({"page":0}),
        json!({"name":" padded"}),
        json!({"type_ids":[1,1]}),
        json!({"type_ids":[0]}),
        json!({"magic_bonuses":[4]}),
        json!({"effect_subtype_id":312}),
        json!({"source_ids":vec![1;51]}),
    ] {
        let q: MagicItemSearchQuery = serde_json::from_value(value).expect("typed invalid query");
        assert!(matches!(q.validate(), Err(SearchError::InvalidInput)));
    }
    for value in [
        json!({"cost_min":-1}),
        json!({"weight_min":2,"weight_max":1}),
    ] {
        let q: EquipmentSearchQuery = serde_json::from_value(value).expect("typed ranges");
        assert!(matches!(q.validate(), Err(SearchError::InvalidInput)));
    }
    let q = EquipmentSearchQuery {
        cost_min: Some(f64::NAN),
        ..Default::default()
    };
    assert!(q.validate().is_err());
}

/// Rejects arbitrary routes and control encodings before cookie attachment.
#[test]
fn guarded_listing_urls() {
    let q = EquipmentSearchQuery {
        cost_min: Some(2.5),
        source_ids: vec![44],
        ..Default::default()
    };
    let url = q.url(WEBSITE).expect("fixed URL");
    assert!(super::query::allowed_url(&url));
    for path in [
        "/equipment/12-rope?page=1",
        "/equipment?page=1&page=2",
        "/equipment?page=1&filter-type=1",
        "/equipment?page=1&filter-source=0",
        "/equipment?page=1&filter-cost-min=NaN",
        "/equipment?page=1#fragment",
        "/magic-items?page=1",
        "/equipment?page=1&filter-source=1&filter-source=1",
    ] {
        assert!(!super::query::allowed_url(
            &reqwest::Url::parse(&format!("{WEBSITE}{path}")).expect("synthetic URL")
        ));
    }
}

/// Builds only invented displayed metadata, not real account or rules data.
fn equipment_page(rows: &str) -> String {
    format!(
        "<form action='/equipment' method='get'><input type='text' name='filter-search' value=''><select name='filter-source'><option value=''></option><option value='44'>Invented source</option></select></form><ul class='listing listing-igear igear-listing'>{rows}</ul>"
    )
}

/// Uses the observed equipment wrapper and exact metadata columns.
fn equipment_row(id: u32) -> String {
    format!(
        "<li><div class='list-row-equipment'><span class='list-row-name-primary-text'><a class='link' href='/equipment/{id}-invented-rope'>Invented rope</a></span><span class='list-row-col-cost'>2 GP</span><span class='list-row-col-weight'>2 lbs</span><div class='notes'>Excluded invented notes</div></div></li>"
    )
}

/// Checks metadata-only projection, empty state, and whole-page validation.
#[test]
fn equipment_projection_and_failures() {
    let q = EquipmentSearchQuery::default();
    let url = q.url(WEBSITE).expect("fixed URL");
    let page = equipment_page(&equipment_row(900001));
    let result =
        website::list(page.as_bytes(), &url, q.filters().expect("filters")).expect("metadata");
    assert_eq!(result["entries"][0]["cost"], "2 GP");
    assert!(result.to_string().find("Excluded").is_none());
    assert!(result.get("source_total").is_none());
    for rows in [
        format!("{}{}", equipment_row(900001), equipment_row(900001)),
        format!("{}<li>malformed unmatched row</li>", equipment_row(900001)),
        equipment_row(900001).replace(
            "/equipment/900001",
            "https://example.invalid/equipment/900001",
        ),
    ] {
        assert!(website::list(equipment_page(&rows).as_bytes(), &url, json!({})).is_err());
    }
    let result = website::list(
        equipment_page("<li class='alert no-results'>Invented empty</li>").as_bytes(),
        &url,
        q.filters().expect("filters"),
    )
    .expect("empty");
    assert_eq!(result["entries"], json!([]));
    assert_eq!(result["pagination"]["next_page"], json!(null));
    assert!(website::list(equipment_page("").as_bytes(), &url, json!({})).is_err());
    assert!(matches!(
        website::list(b"<form id='challenge-form'></form>", &url, json!({})),
        Err(SearchError::BrowserChallenge)
    ));
}

/// Enforces the exact row threshold rather than accepting a partial oversized page.
#[test]
fn row_limit_accepts_100_and_rejects_101() {
    let q = EquipmentSearchQuery::default();
    let url = q.url(WEBSITE).expect("URL");
    let rows: String = (1..=100).map(equipment_row).collect();
    let result =
        website::list(equipment_page(&rows).as_bytes(), &url, json!({})).expect("exact row cap");
    assert_eq!(result["entries"].as_array().expect("entries").len(), 100);
    assert!(matches!(
        website::list(
            equipment_page(&format!("{rows}{}", equipment_row(101))).as_bytes(),
            &url,
            json!({})
        ),
        Err(SearchError::LimitExceeded)
    ));
}

/// Does not manufacture type checkbox echoes from requested URL values.
#[test]
fn magic_types_and_missing_subtype_options() {
    let q = MagicItemSearchQuery {
        type_ids: vec![9],
        ..Default::default()
    };
    let html = "<form action='/magic-items' method='get'><input name='filter-type' type='checkbox' value='0' checked><input name='filter-type' type='checkbox' value='9'><select name='filter-partnered-content'><option value='f' selected>No</option></select></form><ul class='listing listing-rpgmagic-item rpgmagic-item-listing'><div class='info'><span class='item-name'><span class='name'><a class='link' href='/magic-items/900001-invented-sword'>Invented sword</a></span><span class='rarity'>Rare</span></span><span class='item-type'><span class='type'>Weapon</span></span><span class='requires-attunement'>Required</span></div></ul>";
    let result = website::list(
        html.as_bytes(),
        &q.url(WEBSITE).expect("URL"),
        q.filters().expect("filters"),
    )
    .expect("metadata");
    assert_eq!(result["entries"][0]["type"], "Weapon");
    assert!(matches!(
        website::list(
            html.replace(">Weapon<", ">Armor<").as_bytes(),
            &q.url(WEBSITE).expect("URL"),
            json!({})
        ),
        Err(SearchError::IncompleteResult)
    ));
    let subtype = MagicItemSearchQuery {
        effect_type_id: Some(1),
        effect_subtype_id: Some(312),
        ..Default::default()
    };
    assert!(matches!(
        website::list(
            html.as_bytes(),
            &subtype.url(WEBSITE).expect("URL"),
            json!({})
        ),
        Err(SearchError::UnsupportedFilter)
    ));
}

/// Checks notes text, optional empty values, exact byte bounds, and rejected unsafe content.
#[test]
fn magic_notes_projection_and_failures() {
    use crate::item_catalog::fixture::Scenario;
    let query = MagicItemSearchQuery::default();
    let url = query.url(WEBSITE).expect("URL");
    let html = super::fixture::page(
        Scenario::Normal,
        url.as_str().strip_prefix(WEBSITE).expect("route"),
    );
    let notes = "<div class='notes'><span>Invented bonus &amp; versatile</span></div>";
    let read = |body: &str| website::list(body.as_bytes(), &url, json!({}));
    assert_eq!(
        read(&html).expect("notes")["entries"][0]["notes"],
        "Invented bonus & versatile"
    );
    for replacement in ["", "<div class='notes'> \n\t </div>"] {
        assert_eq!(
            read(&html.replace(notes, replacement)).expect("empty notes")["entries"][0]["notes"],
            ""
        );
    }
    let boundary = format!("<div class='notes'>{}</div>", "x".repeat(1024));
    assert_eq!(
        read(&html.replace(notes, &boundary)).expect("bounded notes")["entries"][0]["notes"],
        "x".repeat(1024)
    );
    for replacement in [
        format!("{notes}{notes}"),
        format!("<div class='notes'>{}</div>", "x".repeat(1025)),
        "<div class='notes'><script>invented()</script></div>".to_owned(),
        "<div class='notes'><span onclick='invented()'>Invented</span></div>".to_owned(),
    ] {
        assert!(matches!(
            read(&html.replace(notes, &replacement)),
            Err(SearchError::InvalidResponse)
        ));
    }
}

/// Accepts declared parent pairs and rejects a valid subtype under the wrong parent.
#[test]
fn effect_subtypes_use_declared_relationships() {
    use crate::item_catalog::fixture::Scenario;
    for (parent, child) in [(1, 312), (2, 51), (6, 197)] {
        let query = MagicItemSearchQuery {
            effect_type_id: Some(parent),
            effect_subtype_id: Some(child),
            ..Default::default()
        };
        let url = query.url(WEBSITE).expect("URL");
        let html = super::fixture::page(
            Scenario::Normal,
            url.as_str().strip_prefix(WEBSITE).expect("route"),
        );
        let result =
            website::list(html.as_bytes(), &url, query.filters().expect("filters")).expect("pair");
        assert_eq!(result["filters"]["effect_subtype_id"], child);
    }
    let query = MagicItemSearchQuery {
        effect_type_id: Some(1),
        effect_subtype_id: Some(51),
        ..Default::default()
    };
    let url = query.url(WEBSITE).expect("URL");
    let html = super::fixture::page(
        Scenario::Normal,
        url.as_str().strip_prefix(WEBSITE).expect("route"),
    );
    assert!(matches!(
        website::list(html.as_bytes(), &url, query.filters().expect("filters")),
        Err(SearchError::InvalidInput)
    ));
}

/// Fails the complete preload on missing, duplicate, or malformed unselected relationships.
#[test]
fn effect_subtype_preload_failures() {
    use crate::item_catalog::fixture::Scenario;
    let query = MagicItemSearchQuery {
        effect_type_id: Some(1),
        effect_subtype_id: Some(312),
        ..Default::default()
    };
    let url = query.url(WEBSITE).expect("URL");
    let html = super::fixture::page(
        Scenario::Normal,
        url.as_str().strip_prefix(WEBSITE).expect("route"),
    );
    for broken in [
        html.replace("\"id\":51", "\"id\":197"),
        html.replace("\"type\":2", "\"type\":999"),
        html.replace("\"id\":51", "\"missing\":51"),
        html.replace("\"id\":51", "\"id\":\"51\""),
        html.replace("var data =", "var other ="),
        html.replace("var data = [[", "var data = [[["),
        html.replace(
            "\"name\":\"Invented ember\"}",
            "\"name\":\"Invented ember\"},{}",
        ),
        html.replace(
            "</script>",
            "Waterdeep.Subtypes.initialize(subTypeJSON = data);</script>",
        ),
    ] {
        assert!(matches!(
            website::list(broken.as_bytes(), &url, json!({})),
            Err(SearchError::InvalidResponse)
        ));
    }
    for unsupported in [
        html.replace("Waterdeep.Subtypes.initialize", "Unknown.initialize"),
        html.replace("subTypeJSON = data", "other = data"),
        html.replace("data-select='types'", "data-select='unknown'"),
    ] {
        assert!(matches!(
            website::list(unsupported.as_bytes(), &url, json!({})),
            Err(SearchError::UnsupportedFilter)
        ));
    }
}

/// Checks preserved selectors and one explicit next page, including default omission.
#[test]
fn pagination_keeps_filters() {
    let q = EquipmentSearchQuery::default();
    let page = format!(
        "{}<ul class='b-pagination-list'><li class='b-pagination-item active'>1</li><li><a rel='next' href='/equipment?page=2'>Next</a></li></ul>",
        equipment_page(&equipment_row(900001))
    );
    let result =
        website::list(page.as_bytes(), &q.url(WEBSITE).expect("URL"), json!({})).expect("paging");
    assert_eq!(result["pagination"]["next_page"], 2);
    assert!(
        website::list(
            page.replace("page=2", "page=3").as_bytes(),
            &q.url(WEBSITE).expect("URL"),
            json!({})
        )
        .is_err()
    );
    assert!(
        website::list(
            page.replace("page=2", "page=2&filter-source=44").as_bytes(),
            &q.url(WEBSITE).expect("URL"),
            json!({})
        )
        .is_err()
    );
    assert!(
        website::list(
            page.replace("page=2", "page=2&unknown=").as_bytes(),
            &q.url(WEBSITE).expect("URL"),
            json!({})
        )
        .is_err()
    );
}

/// Exercises every supported control through one identity-bound cookie request.
#[tokio::test]
async fn shared_operations_keep_one_page_and_exact_controls() {
    use crate::item_catalog::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Normal).expect("owned service");
    let equipment = EquipmentSearchQuery {
        name: Some("Invented item".to_owned()),
        cost_min: Some(2.0),
        cost_max: Some(2.0),
        weight_min: Some(2.0),
        weight_max: Some(2.0),
        source_ids: vec![44],
        source_category_ids: vec![1],
        ..Default::default()
    };
    let result = super::equipment(&session, &equipment)
        .await
        .expect("equipment page");
    assert_eq!(result["pagination"]["next_page"], 2);
    assert_eq!(
        fixture::routes(&session),
        vec![
            equipment
                .url(WEBSITE)
                .expect("URL")
                .as_str()
                .strip_prefix(WEBSITE)
                .expect("path")
        ]
    );
    let magic = MagicItemSearchQuery {
        type_ids: vec![9],
        rarity_ids: vec![2],
        tag_ids: vec![7],
        magic_bonuses: vec![1, 2],
        effect_type_id: Some(1),
        effect_subtype_id: Some(312),
        weapon_subtype_ids: vec![9],
        armor_subtype_ids: vec![1],
        condition_ids: vec![1],
        attached_spell_ids: vec![2618844],
        source_ids: vec![44],
        source_category_ids: vec![1],
        attunement: super::query::PartneredContent::Yes,
        charges: super::query::PartneredContent::Yes,
        partnered_content: Some(super::query::PartneredContent::Any),
        ..Default::default()
    };
    let result = super::magic_items(&session, &magic)
        .await
        .expect("magic page");
    assert_eq!(result["filters"]["magic_bonuses"], json!([1, 2]));
    assert_eq!(fixture::routes(&session).len(), 2);
    assert!(
        fixture::routes(&session)
            .iter()
            .all(|r| !r.contains("character/") && !r.contains("/api/"))
    );
}

/// Rejects expiry, denial, malformed pages, count/body excess, and ignored selectors.
#[tokio::test]
async fn source_failures_are_not_partial_success() {
    use crate::item_catalog::fixture::{self, Scenario};
    for scenario in [
        Scenario::Denied,
        Scenario::Rejected,
        Scenario::Expired,
        Scenario::Malformed,
        Scenario::Incomplete,
        Scenario::Duplicate,
        Scenario::Unsupported,
        Scenario::Oversized,
        Scenario::SearchTooMany,
    ] {
        let session = fixture::session(scenario).expect("owned service");
        assert!(
            super::equipment(&session, &EquipmentSearchQuery::default())
                .await
                .is_err()
        );
        assert!(
            super::magic_items(&session, &MagicItemSearchQuery::default())
                .await
                .is_err()
        );
        assert!(fixture::routes(&session).len() <= 2);
    }

    let session = fixture::session(Scenario::Normal).expect("owned service");
    let invalid = EquipmentSearchQuery {
        cost_min: Some(3.0),
        cost_max: Some(2.0),
        ..Default::default()
    };
    assert!(matches!(
        super::equipment(&session, &invalid).await,
        Err(SearchError::InvalidInput)
    ));
    assert!(fixture::routes(&session).is_empty());
    let unknown = EquipmentSearchQuery {
        source_ids: vec![999],
        ..Default::default()
    };
    assert!(matches!(
        super::equipment(&session, &unknown).await,
        Err(SearchError::InvalidInput)
    ));
    assert_eq!(fixture::routes(&session).len(), 1);
    let session = fixture::session(Scenario::BadFilterMetadata).expect("owned service");
    let q = EquipmentSearchQuery {
        source_ids: vec![44],
        ..Default::default()
    };
    assert!(matches!(
        super::equipment(&session, &q).await,
        Err(SearchError::IncompleteResult)
    ));
}

/// Checks the real session guard without widening existing book or spell routes.
#[tokio::test]
async fn cookie_guard_rejects_detail_and_other_resources() {
    use crate::{
        auth::session::SessionErrorKind,
        item_catalog::fixture::{self, Scenario},
    };
    let session = fixture::session(Scenario::Normal).expect("owned service");
    let source = session.item_fixture.as_ref().expect("source");
    let scoped = session.read_scope();
    scoped.account_id().await.expect("bound identity");
    for path in [
        "/equipment/17-rope?page=1",
        "/magic-items/17-sword?page=1",
        "/equipment?page=1&unknown=1",
        "/equipment?page=1&filter-source=1&filter-source=1",
        "/spells?page=1",
        "/sources/example",
    ] {
        assert_eq!(
            scoped
                .get_item_search_html(&source.client, &format!("{}{path}", source.origin))
                .await
                .expect_err("fixed listing guard")
                .kind(),
            SessionErrorKind::UnsupportedContract
        );
    }
    let url = EquipmentSearchQuery::default()
        .url(&source.origin)
        .expect("URL");
    assert!(
        scoped
            .get_book_html(&source.client, url.as_str())
            .await
            .is_err()
    );
    assert!(
        scoped
            .get_spell_html(&source.client, url.as_str())
            .await
            .is_err()
    );
    assert!(fixture::routes(&session).is_empty());
    scoped
        .get_item_search_html(&source.client, url.as_str())
        .await
        .expect("cookie listing");
    assert_eq!(fixture::routes(&session).len(), 1);
}

/// Bounds a stalled authentication step inside the whole search deadline.
#[tokio::test(start_paused = true)]
async fn stalled_session_cannot_outlive_search_deadline() {
    use crate::auth::session::fixture::{self, Scenario};
    let session = fixture::session(Scenario::Waiting).expect("owned session");
    let start = tokio::time::Instant::now();
    assert!(matches!(
        super::equipment(&session, &EquipmentSearchQuery::default()).await,
        Err(SearchError::TimedOut | SearchError::SessionRead(_))
    ));
    assert!(start.elapsed() <= std::time::Duration::from_secs(60));
}

//! Strict listing metadata and checked canonical magic-item description HTML.

use super::{MAX_RECORDS, SearchError as Failure, WEBSITE};
use scraper::{ElementRef, Html, Selector};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

/// Compiles only fixed application selectors.
fn selector(value: &str) -> Result<Selector, Failure> {
    Selector::parse(value).map_err(|_| Failure::InvalidResponse)
}

/// Rejects missing or ambiguous required elements.
fn one<'a>(mut nodes: impl Iterator<Item = ElementRef<'a>>) -> Result<ElementRef<'a>, Failure> {
    let node = nodes.next().ok_or(Failure::InvalidResponse)?;
    if nodes.next().is_some() {
        return Err(Failure::InvalidResponse);
    }
    Ok(node)
}

/// Extracts a bounded displayed value without markup.
fn text(node: ElementRef<'_>) -> Result<String, Failure> {
    let value = node
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if value.len() > 1024 || !crate::public_config::valid_text(&value) {
        return Err(Failure::InvalidResponse);
    }
    Ok(value)
}

/// Reads optional passive listing notes as bounded text; absent or blank notes are empty.
fn notes(row: ElementRef<'_>) -> Result<String, Failure> {
    let notes_selector = selector(".notes")?;
    let mut nodes = row.select(&notes_selector);
    let Some(node) = nodes.next() else {
        return Ok(String::new());
    };
    if nodes.next().is_some() {
        return Err(Failure::InvalidResponse);
    }
    for element in std::iter::once(node).chain(node.descendants().filter_map(ElementRef::wrap)) {
        crate::record_html::page::check_element(element).map_err(|_| Failure::InvalidResponse)?;
    }
    if node.text().all(|value| value.trim().is_empty()) {
        return Ok(String::new());
    }
    text(node)
}

/// Checks one complete canonical detail and preserves its passive description markup.
pub(super) fn show(bytes: &[u8], slug: &str, magic: bool) -> Result<Value, Failure> {
    let body = std::str::from_utf8(bytes).map_err(|_| Failure::InvalidResponse)?;
    let mut document = super::detail_document::parse(body, magic)?;
    if document
        .select(&selector(
            "#challenge-form, script[src*='/cdn-cgi/challenge-platform/'], .cf-challenge",
        )?)
        .next()
        .is_some()
    {
        return Err(Failure::BrowserChallenge);
    }
    if document.select(&selector(
        ".purchase, .unlock, .login-required, .access-denied, .paywall, [class*='purchase'], [class*='unlock']",
    )?).next().is_some() {
        return Err(Failure::UnsupportedDetailContent);
    }
    if !document.errors.is_empty() {
        return Err(if magic {
            Failure::InvalidDetailMarkup
        } else {
            Failure::InvalidResponse
        });
    }
    let canonical = one(document.select(&selector("link[rel='canonical']")?))?;
    let resource = if magic { "magic-items" } else { "equipment" };
    let source_url = format!("{WEBSITE}/{resource}/{slug}");
    if canonical.value().attr("href") != Some(source_url.as_str()) {
        return Err(Failure::InvalidResponse);
    }
    let container = one(document.select(&selector(if magic {
        ".item-details"
    } else {
        ".details-container"
    })?))?;
    let identities: Vec<_> = container
        .value()
        .classes()
        .filter(|class| {
            if magic {
                class.ends_with("-details") && *class != "item-details"
            } else {
                class.starts_with("details-container-equipment-")
            }
        })
        .collect();
    let identity = if magic {
        format!("{slug}-details")
    } else {
        format!("details-container-equipment-{slug}")
    };
    if identities != [identity]
        || (!magic
            && !container.value().has_class(
                "details-container-equipment",
                scraper::CaseSensitivity::CaseSensitive,
            ))
    {
        return Err(Failure::InvalidResponse);
    }
    let name = text(one(document.select(&selector("h1.page-title")?))?)?;
    let (content, description) = if magic {
        let more_info = one(container.select(&selector(".more-info")?))?;
        let content = one(container.select(&selector(".detail-content")?))?;
        if one(more_info.select(&selector(".detail-content")?))?.id() != content.id() {
            return Err(Failure::InvalidResponse);
        }
        (
            content,
            one(content.select(&selector(".more-info-content")?))?,
        )
    } else {
        let main = one(container.select(&selector(".details-container-content")?))?;
        let description =
            one(container.select(&selector(".details-container-content-description")?))?;
        if one(main.select(&selector(".details-container-content-description")?))?.id()
            != description.id()
        {
            return Err(Failure::InvalidResponse);
        }
        (description, description)
    };
    if description.text().all(|value| value.trim().is_empty()) {
        return Err(Failure::InvalidResponse);
    }
    let (id, _) = slug.split_once('-').ok_or(Failure::InvalidInput)?;
    let registration = if magic {
        crate::record_html::page::registration_script(content, "112130694", id)
            .map_err(|_| Failure::UnsupportedDetailContent)?
            .map(|node| node.id())
    } else {
        None
    };
    for node in std::iter::once(content).chain(content.descendants().filter_map(ElementRef::wrap)) {
        if Some(node.id()) == registration {
            continue;
        }
        crate::record_html::page::check_element(node)
            .map_err(|_| Failure::UnsupportedDetailContent)?;
        if matches!(node.value().name(), "audio" | "video" | "canvas")
            || node.value().attrs().any(|(key, value)| {
                matches!(key, "id" | "class") && value.to_ascii_lowercase().contains("advert")
            })
        {
            return Err(Failure::UnsupportedDetailContent);
        }
    }
    if content.text().any(|value| {
        value
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    }) {
        return Err(Failure::UnsupportedDetailContent);
    }
    let content_id = content.id();
    let description_id = description.id();
    let excluded: Vec<_> = content
        .descendants()
        .filter(|node| node.value().is_comment() || Some(node.id()) == registration)
        .map(|node| node.id())
        .collect();
    for id in excluded {
        document
            .tree
            .get_mut(id)
            .ok_or(Failure::InvalidResponse)?
            .detach();
    }
    let content = document
        .tree
        .get(content_id)
        .and_then(ElementRef::wrap)
        .ok_or(Failure::InvalidResponse)?;
    let description = document
        .tree
        .get(description_id)
        .and_then(ElementRef::wrap)
        .ok_or(Failure::InvalidResponse)?;
    Ok(
        json!({"id":id,"slug":slug,"name":name,"source_url":source_url,
        "raw":{"description_html":description.inner_html()},"raw_html":content.html()}),
    )
}

/// Groups exact repeated selectors and inserts only the observed website default.
fn pairs(url: &reqwest::Url) -> BTreeMap<String, Vec<String>> {
    let mut result = BTreeMap::<String, Vec<String>>::new();
    for (key, value) in url.query_pairs().filter(|(key, value)| {
        key != "page" && (!value.is_empty() || key == "filter-partnered-content")
    }) {
        result
            .entry(key.into_owned())
            .or_default()
            .push(value.into_owned());
    }
    if url.path() == "/magic-items" {
        result
            .entry("filter-partnered-content".to_owned())
            .or_insert_with(|| vec!["f".to_owned()]);
    }
    for values in result.values_mut() {
        values.sort();
    }
    result
}

/// Restricts page links to the same observed control set, including blank controls.
fn known_control(key: &str, magic: bool) -> bool {
    use super::query::{CHOICES, EFFECT_IDS, EQUIPMENT_IDS, MAGIC_IDS, RANGES};
    let ids: &[(&str, &str, &str)] = if magic { &MAGIC_IDS } else { &EQUIPMENT_IDS };
    matches!(key, "page" | "filter-search")
        || ids.iter().any(|(_, _, k)| *k == key)
        || (magic
            && EFFECT_IDS
                .iter()
                .chain(CHOICES.iter())
                .any(|(_, _, k)| *k == key))
        || (!magic && RANGES.iter().any(|(_, _, k)| *k == key))
}

/// Applies native select defaults without emulating website JavaScript.
fn selected(control: ElementRef<'_>) -> Result<Vec<String>, Failure> {
    let options: Vec<_> = control.select(&selector("option")?).collect();
    let mut selected: Vec<_> = options
        .iter()
        .copied()
        .filter(|option| option.value().attr("selected").is_some())
        .collect();
    if control.value().attr("multiple").is_none() {
        if selected.len() > 1 {
            return Err(Failure::InvalidResponse);
        }
        if selected.is_empty()
            && let Some(first) = options.into_iter().find(|option| {
                option.value().attr("disabled").is_none()
                    && !option
                        .ancestors()
                        .filter_map(ElementRef::wrap)
                        .take_while(|n| n.value().name() != "select")
                        .any(|n| {
                            n.value().name() == "optgroup" && n.value().attr("disabled").is_some()
                        })
            })
        {
            selected.push(first);
        }
    }
    let mut values: Vec<_> = selected
        .into_iter()
        .map(|option| {
            option
                .value()
                .attr("value")
                .map(str::to_owned)
                .ok_or(Failure::InvalidResponse)
        })
        .collect::<Result<_, _>>()?;
    values.retain(|value| !value.is_empty());
    values.sort();
    Ok(values)
}

/// Reads only the fields used by the website's declared subtype relationship.
#[derive(Deserialize)]
struct EffectSubtype {
    id: i64,
    #[serde(rename = "type")]
    effect_type: i64,
}

/// Checks the fixed dependent-select binding and collects its complete option set.
fn effect_options(
    form: ElementRef<'_>,
    name: &str,
    binding: &str,
) -> Result<HashSet<String>, Failure> {
    let control = one(form
        .select(&selector("select")?)
        .filter(|node| node.value().attr("name") == Some(name)))?;
    if control
        .ancestors()
        .filter_map(ElementRef::wrap)
        .find_map(|node| node.value().attr("data-select"))
        != Some(binding)
    {
        return Err(Failure::UnsupportedFilter);
    }
    let mut values = HashSet::new();
    for option in control.select(&selector("option")?) {
        let value = option
            .value()
            .attr("value")
            .ok_or(Failure::InvalidResponse)?;
        if !values.insert(value.to_owned()) {
            return Err(Failure::InvalidResponse);
        }
    }
    values.remove("");
    Ok(values)
}

/// Parses the observed literal preload without running or fetching JavaScript.
fn effect_data(document: &Html) -> Result<Vec<EffectSubtype>, Failure> {
    const INITIALIZER: &str = "Waterdeep.Subtypes.initialize";
    let scripts: Vec<_> = document
        .select(&selector("script")?)
        .map(|node| node.text().collect::<String>())
        .filter(|code| code.contains(INITIALIZER))
        .collect();
    let [code] = scripts.as_slice() else {
        return Err(if scripts.is_empty() {
            Failure::UnsupportedFilter
        } else {
            Failure::InvalidResponse
        });
    };
    let (before, call) = code
        .split_once(INITIALIZER)
        .ok_or(Failure::InvalidResponse)?;
    if call.contains(INITIALIZER) {
        return Err(Failure::InvalidResponse);
    }
    let arguments = call
        .trim_start()
        .strip_prefix('(')
        .and_then(|call| call.split_once(')'))
        .ok_or(Failure::InvalidResponse)?;
    if arguments.0.split_whitespace().collect::<String>() != "subTypeJSON=data"
        || !arguments.1.trim_start().starts_with(';')
    {
        return Err(Failure::UnsupportedFilter);
    }
    let declarations: Vec<_> = before
        .match_indices("var")
        .filter_map(|(index, _)| {
            let rest = &before[index + 3..];
            if !rest.starts_with(char::is_whitespace) {
                return None;
            }
            rest.trim_start()
                .strip_prefix("data")?
                .trim_start()
                .strip_prefix('=')
        })
        .collect();
    let [declaration] = declarations.as_slice() else {
        return Err(Failure::InvalidResponse);
    };
    let mut decoder =
        serde_json::Deserializer::from_str(declaration).into_iter::<Vec<Vec<EffectSubtype>>>();
    let mut arrays = decoder
        .next()
        .ok_or(Failure::InvalidResponse)?
        .map_err(|_| Failure::InvalidResponse)?;
    if arrays.len() != 1
        || !declaration[decoder.byte_offset()..]
            .trim_start()
            .starts_with(';')
    {
        return Err(Failure::InvalidResponse);
    }
    arrays.pop().ok_or(Failure::InvalidResponse)
}

/// Validates every declared relationship before accepting the selected parent pair.
fn effect_subtype(
    document: &Html,
    form: ElementRef<'_>,
    requested: &BTreeMap<String, Vec<String>>,
) -> Result<(), Failure> {
    let parents = effect_options(form, "filter-effect-type", "types")?;
    let children = effect_options(form, "filter-effect-subtype", "subtypes")?;
    let records = effect_data(document)?;
    if records.len() != children.len() {
        return Err(Failure::InvalidResponse);
    }
    let mut relationships = BTreeMap::new();
    for record in records {
        let id = record.id.to_string();
        let parent = record.effect_type.to_string();
        if !parents.contains(&parent)
            || !children.contains(&id)
            || relationships.insert(id, parent).is_some()
        {
            return Err(Failure::InvalidResponse);
        }
    }
    let parent = requested
        .get("filter-effect-type")
        .and_then(|values| values.first())
        .ok_or(Failure::InvalidInput)?;
    let child = requested
        .get("filter-effect-subtype")
        .and_then(|values| values.first())
        .ok_or(Failure::InvalidInput)?;
    if relationships.get(child) != Some(parent) {
        return Err(Failure::InvalidInput);
    }
    Ok(())
}

/// Confirms available options and echoes; type checkboxes use displayed row types.
fn filters(document: &Html, url: &reqwest::Url) -> Result<Vec<String>, Failure> {
    let absolute = format!("{}{}", super::WEBSITE, url.path());
    let form = one(document.select(&selector("form")?).filter(|f| {
        f.value()
            .attr("action")
            .is_some_and(|action| action == url.path() || action == absolute)
    }))?;
    if !form
        .value()
        .attr("method")
        .is_some_and(|m| m.eq_ignore_ascii_case("get"))
    {
        return Err(Failure::InvalidResponse);
    }
    let requested = pairs(url);
    let controls = selector("[name]")?;
    let options = selector("option")?;
    let mut type_labels = Vec::new();
    for (key, values) in &requested {
        let nodes: Vec<_> = form
            .select(&controls)
            .filter(|n| n.value().attr("name") == Some(key))
            .collect();
        if nodes.is_empty() {
            return Err(Failure::UnsupportedFilter);
        }
        let mut echo;
        if nodes.len() == 1 && nodes[0].value().name() == "select" {
            let mut available = HashSet::new();
            for option in nodes[0].select(&options) {
                let value = option
                    .value()
                    .attr("value")
                    .ok_or(Failure::InvalidResponse)?;
                if !available.insert(value) {
                    return Err(Failure::InvalidResponse);
                }
            }
            if values
                .iter()
                .any(|v| !v.is_empty() && !available.contains(v.as_str()))
            {
                return Err(Failure::InvalidInput);
            }
            echo = selected(nodes[0])?;
        } else if nodes.len() == 1
            && nodes[0].value().name() == "input"
            && matches!(nodes[0].value().attr("type"), Some("text" | "number"))
        {
            echo = vec![nodes[0].value().attr("value").unwrap_or("").to_owned()];
        } else if nodes
            .iter()
            .all(|n| n.value().name() == "input" && n.value().attr("type") == Some("checkbox"))
        {
            let mut available = HashSet::new();
            for node in &nodes {
                let value = node.value().attr("value").ok_or(Failure::InvalidResponse)?;
                if !available.insert(value) {
                    return Err(Failure::InvalidResponse);
                }
            }
            for value in values {
                if !available.contains(value.as_str()) {
                    return Err(Failure::InvalidInput);
                }
                if key == "filter-type" {
                    let types = [
                        (1, "Armor"),
                        (3, "Potion"),
                        (4, "Ring"),
                        (5, "Rod"),
                        (6, "Scroll"),
                        (7, "Staff"),
                        (8, "Wand"),
                        (9, "Weapon"),
                        (10, "Wondrous Item"),
                    ];
                    let label = types
                        .iter()
                        .find(|(id, _)| id.to_string() == *value)
                        .map(|(_, name)| (*name).to_owned())
                        .ok_or(Failure::UnsupportedFilter)?;
                    type_labels.push(label);
                }
            }
            if key == "filter-type" {
                continue;
            }
            echo = nodes
                .iter()
                .filter(|n| n.value().attr("checked").is_some())
                .map(|n| {
                    n.value()
                        .attr("value")
                        .map(str::to_owned)
                        .ok_or(Failure::InvalidResponse)
                })
                .collect::<Result<_, _>>()?;
        } else {
            return Err(Failure::UnsupportedFilter);
        }
        echo.retain(|value| !value.is_empty());
        echo.sort();
        let expected: Vec<_> = values
            .iter()
            .filter(|value| !value.is_empty())
            .cloned()
            .collect();
        if echo != expected {
            return Err(Failure::IncompleteResult);
        }
    }
    if requested.contains_key("filter-effect-subtype") {
        effect_subtype(document, form, &requested)?;
    }
    for node in form.select(&controls) {
        let key = node.value().attr("name").ok_or(Failure::InvalidResponse)?;
        if !key.starts_with("filter-") || requested.contains_key(key) {
            continue;
        }
        let unexpected = if node.value().name() == "select" {
            !selected(node)?.is_empty()
        } else if node.value().attr("type") == Some("checkbox") {
            node.value().attr("checked").is_some()
                && !(key == "filter-type" && node.value().attr("value") == Some("0"))
        } else {
            node.value().attr("value").is_some_and(|v| !v.is_empty())
        };
        if unexpected {
            return Err(Failure::IncompleteResult);
        }
    }
    Ok(type_labels)
}

/// Requires one canonical page parameter or the website's first-page omission.
fn page(url: &reqwest::Url) -> Result<u32, Failure> {
    let values: Vec<_> = url.query_pairs().filter(|(k, _)| k == "page").collect();
    match values.as_slice() {
        [] => Ok(1),
        [(_, value)] => value
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=crate::item_catalog::MAX_PAGE).contains(n) && n.to_string() == *value)
            .ok_or(Failure::IncompleteResult),
        _ => Err(Failure::IncompleteResult),
    }
}

/// Validates every paging link and requires mirrored controls to agree.
fn pagination(
    document: &Html,
    expected: &reqwest::Url,
    empty: bool,
) -> Result<Option<u32>, Failure> {
    let current = page(expected)?;
    let mut outcomes = Vec::new();
    for group in document.select(&selector(".b-pagination-list")?) {
        if empty
            || text(one(group.select(&selector(".b-pagination-item.active")?))?)?
                != current.to_string()
        {
            return Err(Failure::IncompleteResult);
        }
        let mut next = None;
        for link in group.select(&selector("a[href], a[rel~='next']")?) {
            let href = link.value().attr("href").ok_or(Failure::IncompleteResult)?;
            if href.contains('\\') || href.chars().any(char::is_control) {
                return Err(Failure::IncompleteResult);
            }
            let url = expected.join(href).map_err(|_| Failure::IncompleteResult)?;
            let number = page(&url)?;
            if url.origin() != expected.origin()
                || url.path() != expected.path()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.fragment().is_some()
                || url
                    .query_pairs()
                    .any(|(key, _)| !known_control(&key, expected.path().ends_with("/magic-items")))
                || pairs(&url) != pairs(expected)
            {
                return Err(Failure::IncompleteResult);
            }
            let is_next = link
                .value()
                .attr("rel")
                .is_some_and(|r| r.split_ascii_whitespace().any(|v| v == "next"))
                || link
                    .text()
                    .collect::<String>()
                    .trim()
                    .eq_ignore_ascii_case("next");
            if is_next && (current.checked_add(1) != Some(number) || next.replace(number).is_some())
            {
                return Err(Failure::IncompleteResult);
            }
        }
        if next.is_none()
            && group.select(&selector("a[href]")?).any(|link| {
                link.value()
                    .attr("href")
                    .and_then(|h| expected.join(h).ok())
                    .is_some_and(|url| page(&url).is_ok_and(|n| n > current))
            })
        {
            return Err(Failure::IncompleteResult);
        }
        outcomes.push(next);
    }
    if outcomes.windows(2).any(|w| w[0] != w[1]) || (outcomes.is_empty() && current != 1 && !empty)
    {
        return Err(Failure::IncompleteResult);
    }
    Ok(outcomes.first().copied().flatten())
}

/// Checks a metadata link without fetching it or mapping its ID to an API key.
fn identity(
    link: ElementRef<'_>,
    expected: &reqwest::Url,
) -> Result<(String, String, String), Failure> {
    let href = link.value().attr("href").ok_or(Failure::InvalidResponse)?;
    if href.contains('\\') || href.chars().any(char::is_control) {
        return Err(Failure::InvalidResponse);
    }
    let url = expected.join(href).map_err(|_| Failure::InvalidResponse)?;
    let prefix = if expected.path() == "/homebrew/magic-items" {
        "/magic-items/".to_owned()
    } else {
        format!("{}/", expected.path())
    };
    let slug = url
        .path()
        .strip_prefix(&prefix)
        .ok_or(Failure::InvalidResponse)?;
    crate::spell::validate_slug(slug).map_err(|_| Failure::InvalidResponse)?;
    let (id, _) = slug.split_once('-').ok_or(Failure::InvalidResponse)?;
    if url.origin() != expected.origin()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Failure::InvalidResponse);
    }
    Ok((id.to_owned(), slug.to_owned(), url.to_string()))
}

/// Extracts every direct listing row before returning any metadata.
pub(super) fn list(
    bytes: &[u8],
    url: &reqwest::Url,
    filters_value: Value,
) -> Result<Value, Failure> {
    let body = std::str::from_utf8(bytes).map_err(|_| Failure::InvalidResponse)?;
    let document = Html::parse_document(body);
    if document
        .select(&selector(
            "#challenge-form, script[src*='/cdn-cgi/challenge-platform/']",
        )?)
        .next()
        .is_some()
    {
        return Err(Failure::BrowserChallenge);
    }
    let types = filters(&document, url)?;
    let homebrew = url.path() == "/homebrew/magic-items";
    let magic = homebrew || url.path() == "/magic-items";
    let listing = one(document.select(&selector(if magic {
        "ul.listing.listing-rpgmagic-item.rpgmagic-item-listing"
    } else {
        "ul.listing.listing-igear.igear-listing"
    })?))?;
    let rows: Vec<_> = listing.children().filter_map(ElementRef::wrap).collect();
    if rows.len() > MAX_RECORDS {
        return Err(Failure::LimitExceeded);
    }
    if rows.is_empty() {
        return Err(Failure::IncompleteResult);
    }
    let empty = rows.len() == 1
        && rows[0]
            .value()
            .has_class("alert", scraper::CaseSensitivity::CaseSensitive)
        && rows[0]
            .value()
            .has_class("no-results", scraper::CaseSensitivity::CaseSensitive);
    let mut entries = Vec::new();
    let mut ids = HashSet::new();
    if empty
        && rows[0]
            .select(&selector("a, .info, .list-row-equipment")?)
            .next()
            .is_some()
    {
        return Err(Failure::InvalidResponse);
    }
    if !empty {
        for wrapper in rows {
            let row = if homebrew {
                if wrapper.value().name() != "li" {
                    return Err(Failure::InvalidResponse);
                }
                let row = one(wrapper.select(&selector(".list-row-magic-item-homebrew")?))?;
                if row.value().attr("data-type") != Some("magic-items") {
                    return Err(Failure::InvalidResponse);
                }
                row
            } else if magic {
                if wrapper.value().name() != "div"
                    || !wrapper
                        .value()
                        .has_class("info", scraper::CaseSensitivity::CaseSensitive)
                {
                    return Err(Failure::InvalidResponse);
                }
                wrapper
            } else {
                if wrapper.value().name() != "li" {
                    return Err(Failure::InvalidResponse);
                }
                one(wrapper.select(&selector(".list-row-equipment")?))?
            };
            let link = one(row.select(&selector(if magic && !homebrew {
                ".item-name .name a.link"
            } else {
                ".list-row-name-primary-text a.link"
            })?))?;
            let (id, slug, source_url) = identity(link, url)?;
            if !ids.insert(id.clone()) {
                return Err(Failure::ConflictingIdentity);
            }
            let row_slug = row.value().attr("data-slug");
            if (homebrew || row_slug.is_some()) && row_slug != Some(slug.as_str()) {
                return Err(Failure::InvalidResponse);
            }
            let mut entry = json!({"id":id,"slug":slug,"name":text(link)?,"source_url":source_url});
            if homebrew {
                let metadata = text(one(row.select(&selector(".list-row-name-secondary-text")?))?)?;
                let parts: Vec<_> = metadata.split('\u{2022}').map(str::trim).collect();
                let (rarity, item_type) = match parts.as_slice() {
                    [rarity, item_type] | [rarity, item_type, _] => (rarity, item_type),
                    _ => return Err(Failure::InvalidResponse),
                };
                if rarity.is_empty() || item_type.is_empty() {
                    return Err(Failure::InvalidResponse);
                }
                if !types.is_empty() && !types.iter().any(|t| t.eq_ignore_ascii_case(item_type)) {
                    return Err(Failure::IncompleteResult);
                }
                entry["type"] = json!(item_type);
                entry["rarity"] = json!(rarity);
                entry["attunement"] = json!(text(one(
                    row.select(&selector(".list-row-attunement-primary-text")?),
                )?)?);
                entry["notes"] = json!("");
            } else if magic {
                let item_type = text(one(row.select(&selector(".item-type .type")?))?)?;
                if !types.is_empty() && !types.iter().any(|t| t.eq_ignore_ascii_case(&item_type)) {
                    return Err(Failure::IncompleteResult);
                }
                entry["type"] = json!(item_type);
                entry["rarity"] = json!(text(one(row.select(&selector(".rarity")?))?)?);
                entry["attunement"] =
                    json!(text(one(row.select(&selector(".requires-attunement")?))?)?);
                entry["notes"] = json!(notes(row)?);
            } else {
                entry["cost"] = json!(text(one(row.select(&selector(".list-row-col-cost")?))?)?);
                entry["weight"] =
                    json!(text(one(row.select(&selector(".list-row-col-weight")?))?)?);
            }
            entries.push(entry);
        }
    }
    Ok(
        json!({"entries":entries,"source_url":url.as_str(),"filters":filters_value,
        "pagination":{"page":page(url)?,"next_page":pagination(&document,url,empty)?}}),
    )
}

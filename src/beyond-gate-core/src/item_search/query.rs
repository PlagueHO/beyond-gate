//! Bounded website option selectors; these never become item API parameters.

use super::SearchError;
pub use crate::monster::query::PartneredContent;
use crate::{item_catalog::MAX_PAGE, public_config::valid_text};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Equipment model fields, CLI flags, and website option controls.
pub const EQUIPMENT_IDS: [(&str, &str, &str); 2] = [
    ("source_ids", "source-id", "filter-source"),
    (
        "source_category_ids",
        "source-category-id",
        "filter-source-category",
    ),
];
/// Magic model fields, CLI flags, and repeated website controls.
pub const MAGIC_IDS: [(&str, &str, &str); 10] = [
    ("type_ids", "type-id", "filter-type"),
    ("rarity_ids", "rarity-id", "filter-rarity"),
    ("tag_ids", "tag-id", "filter-tags"),
    ("magic_bonuses", "magic-bonus", "filter-magic-bonus"),
    (
        "weapon_subtype_ids",
        "weapon-subtype-id",
        "filter-weapon-subtypes",
    ),
    (
        "armor_subtype_ids",
        "armor-subtype-id",
        "filter-armor-subtypes",
    ),
    ("condition_ids", "condition-id", "filter-conditions"),
    (
        "attached_spell_ids",
        "attached-spell-id",
        "filter-attached-spells",
    ),
    ("source_ids", "source-id", "filter-source"),
    (
        "source_category_ids",
        "source-category-id",
        "filter-source-category",
    ),
];
/// Optional equipment ranges in GP and lbs.
pub const RANGES: [(&str, &str, &str); 4] = [
    ("cost_min", "cost-min", "filter-cost-min"),
    ("cost_max", "cost-max", "filter-cost-max"),
    ("weight_min", "weight-min", "filter-weight-min"),
    ("weight_max", "weight-max", "filter-weight-max"),
];
/// Magic single option selectors; subtype requires a matching type.
pub const EFFECT_IDS: [(&str, &str, &str); 2] = [
    ("effect_type_id", "effect-type-id", "filter-effect-type"),
    (
        "effect_subtype_id",
        "effect-subtype-id",
        "filter-effect-subtype",
    ),
];
/// Three-state website restrictions with distinct omission defaults.
pub const CHOICES: [(&str, &str, &str); 3] = [
    ("attunement", "attunement", "filter-requires-attunement"),
    ("charges", "charges", "filter-has-charges"),
    (
        "partnered_content",
        "partnered-content",
        "filter-partnered-content",
    ),
];

/// Selects one website catalog without merging independently paged sources.
#[derive(Clone, Copy, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HomebrewFilter {
    /// Preserves the official catalog as the default.
    #[default]
    Exclude,
    /// Reads only the separate homebrew catalog.
    Only,
}

/// One equipment search page with website range and source filters.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EquipmentSearchQuery {
    /// One-based website page, default 1.
    #[schemars(range(min = 1, max = 1_000_000))]
    pub page: u32,
    /// Literal name within 256 UTF-8 bytes.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "String", length(min = 1, max = 256))]
    pub name: Option<String>,
    /// Inclusive minimum displayed cost in GP.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "f64", range(min = 0))]
    pub cost_min: Option<f64>,
    /// Inclusive maximum displayed cost in GP.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "f64", range(min = 0))]
    pub cost_max: Option<f64>,
    /// Inclusive minimum weight in lbs.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "f64", range(min = 0))]
    pub weight_min: Option<f64>,
    /// Inclusive maximum weight in lbs.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "f64", range(min = 0))]
    pub weight_max: Option<f64>,
    /// Distinct website source options, not access grants.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub source_ids: Vec<u32>,
    /// Distinct website source-category options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub source_category_ids: Vec<u32>,
}

impl Default for EquipmentSearchQuery {
    /// Defaults only omitted selectors, never explicit null.
    fn default() -> Self {
        Self {
            page: 1,
            name: None,
            cost_min: None,
            cost_max: None,
            weight_min: None,
            weight_max: None,
            source_ids: vec![],
            source_category_ids: vec![],
        }
    }
}

/// One magic-item search page using website options rather than raw API labels.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct MagicItemSearchQuery {
    /// Official-only by default; only selects the separate homebrew catalog.
    pub homebrew: HomebrewFilter,
    /// One-based website page, default 1.
    #[schemars(range(min = 1, max = 1_000_000))]
    pub page: u32,
    /// Literal name within 256 UTF-8 bytes.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "String", length(min = 1, max = 256))]
    pub name: Option<String>,
    /// Website type checkboxes, excluding the unrestricted zero option.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub type_ids: Vec<u32>,
    /// Website rarity options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub rarity_ids: Vec<u32>,
    /// Website tag options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub tag_ids: Vec<u32>,
    /// Distinct magic bonuses 1, 2, or 3.
    #[schemars(length(max = 3), extend("uniqueItems" = true))]
    pub magic_bonuses: Vec<u32>,
    /// Website weapon subtype options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub weapon_subtype_ids: Vec<u32>,
    /// Website armor subtype options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub armor_subtype_ids: Vec<u32>,
    /// Website condition options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub condition_ids: Vec<u32>,
    /// Website attached-spell options, not a spell read grant.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub attached_spell_ids: Vec<u32>,
    /// Website source options, not access grants.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub source_ids: Vec<u32>,
    /// Website source-category options.
    #[schemars(length(max = 50), extend("uniqueItems" = true))]
    pub source_category_ids: Vec<u32>,
    /// Optional website effect type.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "u32", range(min = 1))]
    pub effect_type_id: Option<u32>,
    /// Optional subtype; requires effect_type_id.
    #[serde(deserialize_with = "present")]
    #[schemars(with = "u32", range(min = 1))]
    pub effect_subtype_id: Option<u32>,
    /// Website required-attunement choice, default any.
    pub attunement: PartneredContent,
    /// Website charges choice, default any.
    pub charges: PartneredContent,
    /// Official website choice, default no; unsupported for the homebrew catalog.
    #[serde(deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "PartneredContent")]
    pub partnered_content: Option<PartneredContent>,
}

impl Default for MagicItemSearchQuery {
    /// Preserves website defaults without changing API local-query defaults.
    fn default() -> Self {
        Self {
            homebrew: HomebrewFilter::Exclude,
            page: 1,
            name: None,
            type_ids: vec![],
            rarity_ids: vec![],
            tag_ids: vec![],
            magic_bonuses: vec![],
            weapon_subtype_ids: vec![],
            armor_subtype_ids: vec![],
            condition_ids: vec![],
            attached_spell_ids: vec![],
            source_ids: vec![],
            source_category_ids: vec![],
            effect_type_id: None,
            effect_subtype_id: None,
            attunement: PartneredContent::Any,
            charges: PartneredContent::Any,
            partnered_content: None,
        }
    }
}

/// Rejects an explicit null instead of discarding caller intent.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// Checks common text, page, and repeated-ID bounds before session access.
fn validate(page: u32, name: Option<&str>, arrays: &[&[u32]]) -> Result<(), SearchError> {
    if !(1..=MAX_PAGE).contains(&page)
        || name.is_some_and(|s| s.len() > 256 || !valid_text(s))
        || arrays.iter().map(|a| a.len()).sum::<usize>() > 256
        || arrays.iter().any(|ids| {
            ids.len() > 50
                || ids.contains(&0)
                || ids.iter().collect::<HashSet<_>>().len() != ids.len()
        })
    {
        return Err(SearchError::InvalidInput);
    }
    Ok(())
}

/// Starts an explicit fixed website page without arbitrary caller URLs.
fn url(
    path: &str,
    origin: &str,
    page: u32,
    name: Option<&str>,
) -> Result<reqwest::Url, SearchError> {
    let mut url =
        reqwest::Url::parse(&format!("{origin}{path}")).map_err(|_| SearchError::InvalidInput)?;
    url.query_pairs_mut().append_pair("page", &page.to_string());
    if let Some(name) = name {
        url.query_pairs_mut().append_pair("filter-search", name);
    }
    Ok(url)
}

/// Appends repeated options without deduplicating or changing their order.
fn ids(url: &mut reqwest::Url, mappings: &[(&str, &str, &str)], values: &[&[u32]]) {
    for ((_, _, key), values) in mappings.iter().zip(values) {
        for id in *values {
            url.query_pairs_mut().append_pair(key, &id.to_string());
        }
    }
}

/// Serializes the supplied selectors separately from pagination.
fn filters(query: &impl Serialize) -> Result<Value, SearchError> {
    let mut value = serde_json::to_value(query).map_err(|_| SearchError::InvalidInput)?;
    value
        .as_object_mut()
        .ok_or(SearchError::InvalidInput)?
        .remove("page");
    Ok(value)
}

impl EquipmentSearchQuery {
    /// Checks numeric bounds, distinct IDs, page, and literal text.
    ///
    /// # Errors
    ///
    /// Rejects inverted, nonfinite, negative, or excessive selectors.
    pub fn validate(&self) -> Result<(), SearchError> {
        validate(
            self.page,
            self.name.as_deref(),
            &[&self.source_ids, &self.source_category_ids],
        )?;
        for (min, max) in [
            (self.cost_min, self.cost_max),
            (self.weight_min, self.weight_max),
        ] {
            if [min, max]
                .into_iter()
                .flatten()
                .any(|v| !v.is_finite() || v < 0.0)
                || min.zip(max).is_some_and(|(min, max)| min > max)
            {
                return Err(SearchError::InvalidInput);
            }
        }
        Ok(())
    }

    /// Builds only observed equipment website controls.
    pub(crate) fn url(&self, origin: &str) -> Result<reqwest::Url, SearchError> {
        let mut url = url("/equipment", origin, self.page, self.name.as_deref())?;
        ids(
            &mut url,
            &EQUIPMENT_IDS,
            &[&self.source_ids, &self.source_category_ids],
        );
        for ((_, _, key), value) in RANGES.iter().zip([
            self.cost_min,
            self.cost_max,
            self.weight_min,
            self.weight_max,
        ]) {
            if let Some(value) = value {
                url.query_pairs_mut().append_pair(key, &value.to_string());
            }
        }
        Ok(url)
    }

    /// Reports selectors without manufacturing source counts.
    pub(crate) fn filters(&self) -> Result<Value, SearchError> {
        filters(self)
    }
}

impl MagicItemSearchQuery {
    /// Returns repeated values in the declared website control order.
    fn id_values(&self) -> [&[u32]; 10] {
        [
            &self.type_ids,
            &self.rarity_ids,
            &self.tag_ids,
            &self.magic_bonuses,
            &self.weapon_subtype_ids,
            &self.armor_subtype_ids,
            &self.condition_ids,
            &self.attached_spell_ids,
            &self.source_ids,
            &self.source_category_ids,
        ]
    }

    /// Checks local limits and required subtype/type pairing.
    ///
    /// # Errors
    ///
    /// Rejects invalid pages, text, IDs, bonuses, or unpaired subtypes.
    pub fn validate(&self) -> Result<(), SearchError> {
        validate(self.page, self.name.as_deref(), &self.id_values())?;
        if self.homebrew == HomebrewFilter::Only
            && (!self.source_ids.is_empty()
                || !self.source_category_ids.is_empty()
                || self.partnered_content.is_some())
        {
            return Err(SearchError::UnsupportedFilter);
        }
        if self.magic_bonuses.iter().any(|n| !(1..=3).contains(n))
            || self.effect_type_id == Some(0)
            || self.effect_subtype_id == Some(0)
            || (self.effect_subtype_id.is_some() && self.effect_type_id.is_none())
        {
            return Err(SearchError::InvalidInput);
        }
        Ok(())
    }

    /// Builds website parameters with explicit three-state choices.
    pub(crate) fn url(&self, origin: &str) -> Result<reqwest::Url, SearchError> {
        let mut url = url(
            if self.homebrew == HomebrewFilter::Only {
                "/homebrew/magic-items"
            } else {
                "/magic-items"
            },
            origin,
            self.page,
            self.name.as_deref(),
        )?;
        ids(&mut url, &MAGIC_IDS, &self.id_values());
        for ((_, _, key), value) in EFFECT_IDS
            .iter()
            .zip([self.effect_type_id, self.effect_subtype_id])
        {
            if let Some(value) = value {
                url.query_pairs_mut().append_pair(key, &value.to_string());
            }
        }
        for ((_, _, key), choice) in CHOICES.iter().zip([
            self.attunement,
            self.charges,
            self.partnered_content.unwrap_or(PartneredContent::No),
        ]) {
            if self.homebrew == HomebrewFilter::Only && *key == "filter-partnered-content" {
                continue;
            }
            url.query_pairs_mut().append_pair(
                key,
                match choice {
                    PartneredContent::Any => "",
                    PartneredContent::Yes => "t",
                    PartneredContent::No => "f",
                },
            );
        }
        Ok(url)
    }

    /// Reports website selectors independently of the API local filters.
    pub(crate) fn filters(&self) -> Result<Value, SearchError> {
        let mut value = filters(self)?;
        if self.homebrew == HomebrewFilter::Exclude {
            value["partnered_content"] =
                serde_json::to_value(self.partnered_content.unwrap_or(PartneredContent::No))
                    .map_err(|_| SearchError::InvalidInput)?;
        }
        Ok(value)
    }
}

/// Accepts canonical listing controls or one complete magic detail key before cookies.
pub(crate) fn allowed_url(url: &reqwest::Url) -> bool {
    if url.fragment().is_some() || url.query().map_or(0, str::len) > 16 * 1024 {
        return false;
    }
    if let Some(slug) = url.path().strip_prefix("/magic-items/") {
        return tooltip_url(url) || (url.query().is_none() && super::validate_slug(slug).is_ok());
    }
    if let Some(slug) = url.path().strip_prefix("/equipment/") {
        return url.query().is_none() && super::validate_slug(slug).is_ok();
    }

    let magic = match url.path() {
        "/equipment" => false,
        "/magic-items" | "/homebrew/magic-items" => true,
        _ => return false,
    };
    let mappings: &[(&str, &str, &str)] = if magic { &MAGIC_IDS } else { &EQUIPMENT_IDS };
    let mut fields = serde_json::Map::new();
    for (key, value) in url.query_pairs() {
        if let Some((field, _, _)) = mappings.iter().find(|(_, _, k)| *k == key) {
            let Ok(id) = value.parse::<u32>() else {
                return false;
            };
            if id.to_string() != value {
                return false;
            }
            let Some(values) = fields
                .entry((*field).to_owned())
                .or_insert_with(|| json!([]))
                .as_array_mut()
            else {
                return false;
            };
            values.push(json!(id));
            continue;
        }
        let (field, parsed) = if key == "page" {
            let Ok(page) = value.parse::<u32>() else {
                return false;
            };
            if page.to_string() != value {
                return false;
            }
            ("page", json!(page))
        } else if key == "filter-search" {
            ("name", json!(value))
        } else if !magic && let Some((field, _, _)) = RANGES.iter().find(|(_, _, k)| *k == key) {
            let Ok(number) = value.parse::<f64>() else {
                return false;
            };
            if !number.is_finite() || number.to_string() != value {
                return false;
            }
            (*field, json!(number))
        } else if magic && let Some((field, _, _)) = EFFECT_IDS.iter().find(|(_, _, k)| *k == key) {
            let Ok(id) = value.parse::<u32>() else {
                return false;
            };
            if id.to_string() != value {
                return false;
            }
            (*field, json!(id))
        } else if magic && let Some((field, _, _)) = CHOICES.iter().find(|(_, _, k)| *k == key) {
            let choice = match value.as_ref() {
                "" => "any",
                "t" => "yes",
                "f" => "no",
                _ => return false,
            };
            (*field, json!(choice))
        } else {
            return false;
        };
        if fields.insert(field.to_owned(), parsed).is_some() {
            return false;
        }
    }
    let homebrew = url.path() == "/homebrew/magic-items";
    if homebrew {
        fields.insert("homebrew".to_owned(), json!("only"));
    }
    fields.contains_key("page")
        && if magic {
            (homebrew || fields.contains_key("partnered_content"))
                && serde_json::from_value::<MagicItemSearchQuery>(fields.into())
                    .is_ok_and(|q| q.validate().is_ok())
        } else {
            serde_json::from_value::<EquipmentSearchQuery>(fields.into())
                .is_ok_and(|q| q.validate().is_ok())
        }
}

/// Permits only one canonical numeric tooltip route with the fixed data callback.
pub(crate) fn tooltip_url(url: &reqwest::Url) -> bool {
    let Some(id) = url
        .path()
        .strip_prefix("/magic-items/")
        .and_then(|value| value.strip_suffix("/tooltip"))
    else {
        return false;
    };
    super::numeric_id(id)
        && url.fragment().is_none()
        && url.query_pairs().collect::<Vec<_>>()
            == [("callback".into(), super::TOOLTIP_CALLBACK.into())]
}

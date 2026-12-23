//! Shared code for the Beyond Gate CLI and MCP server.
//!
//! The bounded HTTP boundary requires explicit origins. Local auth operations use one protected
//! credential entry. Windows CLI login calls the shared service-validation/save
//! API after paired submission; Windows browser setup is implemented. Both adapters
//! expose fresh Windows/Linux validation through shared process-local session reuse.
//! Library and book reads use the shared session. Book reads require fresh
//! positive library evidence and checked canonical cookie pages for each operation.
//! Character and campaign reads use fixed, bounded operations through a
//! selected process-only or saved session on Windows and Linux. Synthetic tests validate adapter behavior, not
//! live source compatibility. No operation caches book content.
//! Class/subclass reads expose only checked catalog metadata, never raw rules definitions.
//! Species reads return bounded identity and legacy/subrace metadata, with unchanged selected records.
//! Monster reads expose one explicit page or unchanged selected detail with fresh access code 1 or 2;
//! denied code 4 and unverified access cases never produce content.
//! Background reads expose website metadata or one raw definition selected from a fresh,
//! complete authenticated collection. Oversized collections fail at the unchanged 1 MiB cap.
//! Feat reads expose bounded website metadata. Protected detail is unsupported before
//! credential access until its source contract is verified; selected raw data is synthetic-only.
//! Core item API reads share one mixed page, classify explicit raw flags, and preserve selected
//! definitions with required composite identity and source-page context. Absence is never global.
//! Magic-item list filters use raw labels locally; no global search or extra page is fetched.
//! Separate item searches return one cookie website metadata page with website option filters.
//! Effect subtypes validate the listing's declared ID/parent relationships without running scripts.

pub mod auth;
pub mod background;
pub mod book;
pub mod character_campaign;
pub mod class_catalog;
pub mod feat;
pub mod http;
pub mod item_catalog;
pub mod item_search;
pub mod library;
pub mod monster;
mod public_config;
pub mod record_html;
pub mod species;
pub mod spell;

/// Describes the current boundary of the runnable foundation.
///
/// A constant string has a `'static` lifetime: its text is stored in the binary,
/// so callers can borrow it without allocating or managing an owned `String`.
///
/// # Examples
///
/// ```
/// use beyond_gate_core::FOUNDATION_NOTICE;
///
/// assert!(FOUNDATION_NOTICE.contains("bounded"));
/// ```
pub const FOUNDATION_NOTICE: &str = "Local auth status/logout, CLI completions, and local MCP serving are available. Human-controlled Windows browser login and protected saving are available after explicit extension setup. Windows and Linux share process-only environment input, hidden CLI input, explicit protected import, and bounded session validation and reuse. Book list discovers bounded Web-catalog metadata and evidence. Book outline/read and their MCP tools check fresh library evidence and canonical cookie pages, with explicit bounded continuation. Character and campaign reads use fixed, bounded operations through the selected session; live source compatibility has not been validated. Class/subclass list and show return bounded catalog metadata only, not rules text or raw definitions; native compatibility has not been validated. Monster list/show return one explicit page or unchanged selected detail with fresh access code 1 or 2; code 4 is denied and unverified codes, including 3, are unsupported. Live monster CLI/MCP output remains unverified. Background list/show return filtered metadata or one unchanged definition from a fresh complete collection without ownership claims. The observed background collection exceeds the unchanged 1 MiB cap and fails explicitly; native acceptance has not been run. Equipment show accepts numeric website IDs from the last successful equipment list/search or full website slugs. Equipment list/search replaces a bounded public ID-to-slug hint index; write failures fail the operation. Missing or malformed hints fail explicitly; full slugs need no index. Hints store no content, credentials, account IDs, filters, or access status and never grant access. Each equipment show checks fresh access and exact canonical identity with one cookie GET. Magic-item numeric show checks tooltip metadata and one exact-ID lookup page before canonical detail; full slugs use one detail GET. Both show operations return complete checked description HTML, not API JSON, with optional raw_html default false. Selected Windows magic full-slug and numeric CLI acceptance passed. Selected Windows in-process equipment CLI list-to-numeric-show acceptance passed for Dagger; standalone equipment account launch remains unverified. Equipment list/search sends all seven website filters before pagination. Magic-item list/search sends Basic and Advanced Filters before pagination; compact item lists expose numeric IDs and JSON retains full slugs. Lists return website metadata and explicit paging. Core item API readers remain unchanged. No generated slug, API identity mapping, content cache, global scan, automatic continuation, or fallback is added. Wider native reads, live MCP/Linux, and real owned/shared behavior remain unverified. Linux browser login and macOS production reads remain deferred.";

use std::{collections::HashMap, hash::Hash};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use url::Url;

const VIRTUAL: &str = "Virtual";
const AFRICA: &str = "Africa";
const ASIA: &str = "Asia";
const EUROPE: &str = "Europe";
const NORTH_AMERICA: &str = "North America";
const OCEANIA: &str = "Oceania";
const SOUTH_AMERICA: &str = "South America";

/// Regional headers for events
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub enum Region {
    Virtual,
    Africa,
    Asia,
    Europe,
    #[serde(rename = "North America")]
    NorthAmerica,
    Oceania,
    #[serde(rename = "South America")]
    SouthAmerica,
}

impl Region {
    pub const ALL: [Region; 7] = [
        Region::Virtual,
        Region::Africa,
        Region::Asia,
        Region::Europe,
        Region::NorthAmerica,
        Region::Oceania,
        Region::SouthAmerica,
    ];
}

impl std::fmt::Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Virtual => VIRTUAL,
            Self::Africa => AFRICA,
            Self::Asia => ASIA,
            Self::Europe => EUROPE,
            Self::NorthAmerica => NORTH_AMERICA,
            Self::Oceania => OCEANIA,
            Self::SouthAmerica => SOUTH_AMERICA,
        };
        write!(f, "{s}")
    }
}

impl std::str::FromStr for Region {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            VIRTUAL => Ok(Self::Virtual),
            AFRICA => Ok(Self::Africa),
            ASIA => Ok(Self::Asia),
            EUROPE => Ok(Self::Europe),
            NORTH_AMERICA => Ok(Self::NorthAmerica),
            OCEANIA => Ok(Self::Oceania),
            SOUTH_AMERICA => Ok(Self::SouthAmerica),
            _ => Err(format!("invalid region '{s}'")),
        }
    }
}

/// A markdown formatted link, like "[My Label](https://google.com)"
#[derive(Debug)]
pub struct MarkdownLink {
    label: String,
    url: Url,
}

impl MarkdownLink {
    pub fn new(label: String, url: Url) -> Self {
        Self { label, url }
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Parsed event date, can be from a single date like "2025-08-03" or a date range like "2025-08-03 - 2025-08-05"
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EventDate {
    Date(Date),
    DateRange { start: Date, end: Date },
}

impl EventDate {
    pub fn overlaps(&self, range_start: Date, range_end: Date) -> bool {
        match self {
            Self::Date(date) => date >= &range_start && date <= &range_end,
            Self::DateRange { start, end } => start <= &range_end && end >= &range_start,
        }
    }
}

impl std::fmt::Display for EventDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventDate::Date(date) => write!(f, "{date}"),
            EventDate::DateRange { start, end } => write!(f, "{start} - {end}"),
        }
    }
}

/// Parsed event location, from things like "Virtual", "Virtual (Seattle, WA, US)", "Stockholm, SE", etc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventLocation {
    Virtual,
    // TODO: make an actual location type for more validation
    VirtualWithLocation(String),
    Hybrid(String),
    InPerson(String),
}

impl std::fmt::Display for EventLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Virtual => f.write_str("Virtual"),
            Self::VirtualWithLocation(location) => write!(f, "Virtual ({location})"),
            Self::Hybrid(location) => write!(f, "Hybrid ({location})"),
            Self::InPerson(location) => write!(f, "{location}"),
        }
    }
}

/// The group organizing the event with a link to their homepage, from things like "[Rust Nurnberg DE](https://www.meetup.com/rust-noris/)"
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventGroup {
    name: String,
    url: Url,
}

impl std::fmt::Display for EventGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]({})", self.name, self.url)
    }
}

impl From<MarkdownLink> for EventGroup {
    fn from(value: MarkdownLink) -> Self {
        Self {
            name: value.label,
            url: value.url,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventGroups(Vec<EventGroup>);

impl From<Vec<EventGroup>> for EventGroups {
    fn from(value: Vec<EventGroup>) -> Self {
        Self(value)
    }
}

impl std::ops::Deref for EventGroups {
    type Target = [EventGroup];

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl std::fmt::Display for EventGroups {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = self
            .0
            .iter()
            .map(|eg| eg.to_string())
            .collect::<Vec<_>>()
            .join(" + ");
        write!(f, "{result}")
    }
}

// An event overview line, e.g. "* 2024-10-29 | Aarhus, DK | [Rust Aarhus](https://www.meetup.com/rust-aarhus/)"
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventOverview {
    date: EventDate,
    location: EventLocation,
    groups: EventGroups,
}

impl EventOverview {
    pub fn new(date: EventDate, location: EventLocation, groups: EventGroups) -> Self {
        Self {
            date,
            location,
            groups,
        }
    }
    pub fn date(&self) -> &EventDate {
        &self.date
    }

    pub fn location(&self) -> &EventLocation {
        &self.location
    }

    pub fn groups(&self) -> &[EventGroup] {
        &self.groups
    }
}

impl Ord for EventOverview {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // sort by start date if we have a date range
        let date = match self.date {
            EventDate::Date(date) => date,
            EventDate::DateRange { start, end: _ } => start,
        };

        let other_date = match other.date {
            EventDate::Date(date) => date,
            EventDate::DateRange { start, end: _ } => start,
        };

        // first sort by date. if those are equal, use the string representation of the locations
        date.cmp(&other_date)
            .then_with(|| self.location.to_string().cmp(&other.location.to_string()))
    }
}

impl PartialOrd for EventOverview {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for EventOverview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let date = self.date;
        let location = &self.location;
        let groups = &self.groups;

        write!(f, "{date} | {location} | {groups}")
    }
}

/// The actual event title and link to information specific to that event, from things like:
/// "    * [**Rust Nürnberg online**](https://www.meetup.com/rust-noris/events/300820274/)"
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    name: String,
    url: Url,
}

impl Event {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn url(&self) -> &Url {
        &self.url
    }
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // we strip the bold when we read the link, just put it back here for formatting
        write!(f, "[**{}**]({})", self.name, self.url)
    }
}

impl From<MarkdownLink> for Event {
    fn from(value: MarkdownLink) -> Self {
        let name = value
            .label
            .strip_prefix("**")
            .and_then(|s| s.strip_suffix("**"))
            .unwrap_or(&value.label);
        Self {
            name: name.to_owned(),
            url: value.url,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Events(Vec<Event>);

impl From<Vec<Event>> for Events {
    fn from(value: Vec<Event>) -> Self {
        Self(value)
    }
}

impl std::ops::Deref for Events {
    type Target = [Event];

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl std::fmt::Display for Events {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = self
            .0
            .iter()
            .map(|eg| eg.to_string())
            .collect::<Vec<_>>()
            .join(" + ");
        write!(f, "{result}")
    }
}

/// A fully parsed event with all information from the events section, e.g.:
/// "* 2024-10-29 | Aarhus, DK | [Rust Aarhus](https://www.meetup.com/rust-aarhus/)"
/// "   * [**Hack Night**](https://www.meetup.com/rust-aarhus/events/303479865)"
/// An event can have multiple groups hosting it and multiple links to the same event
#[derive(Clone, Debug)]
pub struct EventListing {
    overview: EventOverview,
    events: Events,
}

impl EventListing {
    pub fn overview(&self) -> &EventOverview {
        &self.overview
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    fn matches_for_merge(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }

        // Multi-link listings may represent co-hosted events; don't guess which
        // individual event or organizer should determine their identity.
        let ([event], [other_event]) = (self.events(), other.events()) else {
            return false;
        };
        let ([group], [other_group]) = (self.overview.groups(), other.overview.groups()) else {
            return false;
        };
        if !is_meetup_url(&event.url) || !is_meetup_url(&other_event.url) {
            return false;
        }

        let Some(group_slug) = meetup_group_slug(&group.url) else {
            return false;
        };
        meetup_group_slug(&other_group.url) == Some(group_slug)
            && self.overview.date == other.overview.date
            && normalize_title(&event.name) == normalize_title(&other_event.name)
    }
}

fn is_meetup_url(url: &Url) -> bool {
    matches!(url.host_str(), Some("meetup.com" | "www.meetup.com"))
}

fn meetup_group_slug(url: &Url) -> Option<&str> {
    if !is_meetup_url(url) {
        return None;
    }
    let path = url.path().trim_matches('/');
    let slug = path.strip_suffix("/events").unwrap_or(path);
    (!slug.is_empty() && !slug.contains('/')).then_some(slug)
}

fn normalize_title(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

impl Ord for EventListing {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.overview.cmp(&other.overview)
    }
}

impl PartialOrd for EventListing {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for EventListing {
    /// Hash the event - this should uniquely identify the event. We use this when reading in new events
    /// to determine if an event is the same or not. We do this because event dates, titles, etc. can change, and
    /// we want to follow the same event if its updated and not duplicate it (with the old event being incorrect)
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.events
            .as_ref()
            .iter()
            .map(|e| {
                // depending on event formatting, sometimes we get events with trailing /, sometimes we don't.
                // because we are just trying to figure out which events are duplicate here, strip the / to standardize
                // things a bit. doing it here means we don't have to mess with the actual event url formatting
                let url = e.url.as_str();
                url.strip_suffix('/').unwrap_or(url)
            })
            .collect::<Vec<&str>>()
            .hash(state);
    }
}

impl PartialEq for EventListing {
    /// needed for comparison when putting into our hash set, see Hash impl above
    fn eq(&self, other: &Self) -> bool {
        let self_urls: Vec<_> = self
            .events
            .iter()
            .map(|e| {
                let url = e.url.as_str();
                url.strip_suffix('/').unwrap_or(url)
            })
            .collect();

        let other_urls: Vec<_> = other
            .events
            .iter()
            .map(|e| {
                let url = e.url.as_str();
                url.strip_suffix('/').unwrap_or(url)
            })
            .collect();

        self_urls == other_urls
    }
}

impl Eq for EventListing {}

impl std::fmt::Display for EventListing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut formatted = "* ".to_owned();
        formatted.push_str(&self.overview.to_string());
        formatted.push('\n');
        formatted.push_str("    * ");
        formatted.push_str(&self.events.to_string());
        formatted.push('\n');

        write!(f, "{formatted}")
    }
}

// TODO: probably don't need this
impl From<(EventOverview, Events)> for EventListing {
    fn from(value: (EventOverview, Events)) -> Self {
        Self {
            overview: value.0,
            events: value.1,
        }
    }
}

/// Event data as exchanged with an external collector.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CollectedEvent {
    pub name: String,
    pub location: String,
    pub date: String,
    pub url: String,
    #[serde(rename = "virtual")]
    pub is_virtual: bool,
    pub organizer_name: String,
    pub organizer_url: String,
    #[serde(rename = "hybrid")]
    pub is_hybrid: bool,
}

#[derive(Debug)]
pub enum CollectedEventError {
    InvalidDate(jiff::Error),
    InvalidEventUrl(url::ParseError),
    InvalidOrganizerUrl(url::ParseError),
}

impl std::fmt::Display for CollectedEventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDate(error) => {
                write!(f, "invalid date, expected YYYY-MM-DD: {error}")
            }
            Self::InvalidEventUrl(error) => write!(f, "invalid event URL: {error}"),
            Self::InvalidOrganizerUrl(error) => write!(f, "invalid organizer URL: {error}"),
        }
    }
}

impl std::error::Error for CollectedEventError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidDate(error) => Some(error),
            Self::InvalidEventUrl(error) | Self::InvalidOrganizerUrl(error) => Some(error),
        }
    }
}

impl TryFrom<CollectedEvent> for EventListing {
    type Error = CollectedEventError;

    fn try_from(collected: CollectedEvent) -> Result<Self, Self::Error> {
        let date = Date::strptime("%Y-%m-%d", &collected.date)
            .map_err(CollectedEventError::InvalidDate)?;
        let event_url = Url::parse(&collected.url).map_err(CollectedEventError::InvalidEventUrl)?;
        let organizer_url = Url::parse(&collected.organizer_url)
            .map_err(CollectedEventError::InvalidOrganizerUrl)?;

        let location = if collected.is_hybrid {
            EventLocation::Hybrid(collected.location)
        } else if collected.is_virtual && collected.location.trim().is_empty() {
            EventLocation::Virtual
        } else if collected.is_virtual {
            EventLocation::VirtualWithLocation(collected.location)
        } else {
            EventLocation::InPerson(collected.location)
        };
        let group = EventGroup {
            name: collected.organizer_name,
            url: organizer_url,
        };
        let overview = EventOverview {
            date: EventDate::Date(date),
            location,
            groups: EventGroups(vec![group]),
        };
        let event = Event {
            name: collected.name,
            url: event_url,
        };

        Ok(Self {
            overview,
            events: Events(vec![event]),
        })
    }
}

/// Collected events grouped by their TWIR region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct CollectedEventsByRegion(HashMap<Region, Vec<CollectedEvent>>);

impl CollectedEventsByRegion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, event: CollectedEvent, region: Region) {
        self.0.entry(region).or_default().push(event);
    }
}

#[derive(Debug)]
pub struct CollectedEventsError {
    region: Region,
    event_name: String,
    source: CollectedEventError,
}

impl std::fmt::Display for CollectedEventsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid collected event '{}' in {}: {}",
            self.event_name, self.region, self.source
        )
    }
}

impl std::error::Error for CollectedEventsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug)]
pub struct EventsByRegion(HashMap<Region, Vec<EventListing>>);

impl EventsByRegion {
    pub fn new() -> Self {
        EventsByRegion(HashMap::new())
    }

    pub fn add(&mut self, listing: EventListing, region: Region) {
        self.0.entry(region).or_default().push(listing)
    }

    pub fn partition_by_date_range(
        &self,
        start: Date,
        end: Date,
    ) -> (Self, Vec<(Region, EventListing)>) {
        let mut included = Self::new();
        let mut excluded = Vec::new();

        for region in Region::ALL {
            if let Some(events) = self.0.get(&region) {
                for event in events {
                    if event.overview.date.overlaps(start, end) {
                        included.add(event.clone(), region);
                    } else {
                        excluded.push((region, event.clone()));
                    }
                }
            }
        }

        (included, excluded)
    }

    pub fn merge(&self, other: &EventsByRegion) -> Self {
        let mut updated = EventsByRegion::new();

        for region in Region::ALL {
            let mut merged: Vec<EventListing> = Vec::new();
            // Incoming listings take precedence; the first incoming match wins.
            // Compare against all candidates, not just retained listings, because
            // URL-or-metadata matching is not transitive.
            let mut seen: Vec<&EventListing> = Vec::new();
            for event in other
                .0
                .get(&region)
                .into_iter()
                .flatten()
                .chain(self.0.get(&region).into_iter().flatten())
            {
                if !seen
                    .iter()
                    .any(|candidate| candidate.matches_for_merge(event))
                {
                    merged.push(event.clone());
                }
                seen.push(event);
            }
            for event in merged {
                updated.add(event, region);
            }
        }

        updated
    }
}

impl Default for EventsByRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl From<HashMap<Region, Vec<EventListing>>> for EventsByRegion {
    fn from(value: HashMap<Region, Vec<EventListing>>) -> Self {
        Self(value)
    }
}

impl TryFrom<CollectedEventsByRegion> for EventsByRegion {
    type Error = CollectedEventsError;

    fn try_from(collected: CollectedEventsByRegion) -> Result<Self, Self::Error> {
        let mut events = Self::new();
        for (region, collected_events) in collected.0 {
            for collected_event in collected_events {
                let event_name = collected_event.name.clone();
                let listing = EventListing::try_from(collected_event).map_err(|source| {
                    CollectedEventsError {
                        region,
                        event_name,
                        source,
                    }
                })?;
                events.add(listing, region);
            }
        }
        Ok(events)
    }
}

impl<'a> IntoIterator for &'a EventsByRegion {
    type Item = (&'a Region, &'a Vec<EventListing>);
    type IntoIter = std::collections::hash_map::Iter<'a, Region, Vec<EventListing>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl std::fmt::Display for EventsByRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output = String::new();

        for region in Region::ALL {
            let Some(events) = self.0.get(&region).filter(|events| !events.is_empty()) else {
                continue;
            };
            let mut events = events.clone();
            events.sort();

            output.push_str(&format!("### {region}\n"));
            for event in events {
                output.push_str(&event.to_string());
            }
            output.push('\n');
        }

        f.write_str(&output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collected_event() -> CollectedEvent {
        CollectedEvent {
            name: "Test Event".to_owned(),
            location: "Berlin, DE".to_owned(),
            date: "2024-10-25".to_owned(),
            url: "https://example.com/events/1/".to_owned(),
            is_virtual: true,
            organizer_name: "Test Group".to_owned(),
            organizer_url: "https://example.com/group/".to_owned(),
            is_hybrid: false,
        }
    }

    fn meetup_event(id: &str) -> EventListing {
        let mut collected = collected_event();
        collected.name = "Mid-month Rustful".to_owned();
        collected.url = format!("https://www.meetup.com/rustdc/events/{id}/");
        collected.organizer_url = "https://www.meetup.com/rustdc/events/".to_owned();
        EventListing::try_from(collected).unwrap()
    }

    #[test]
    fn merge_replaces_meetup_alias_with_incoming_listing() {
        let mut current = EventsByRegion::new();
        current.add(meetup_event("fhvsztyjcpbwb"), Region::Virtual);
        let mut incoming = EventsByRegion::new();
        let mut replacement = meetup_event("317182776");
        replacement.overview.groups.0[0].url = Url::parse("https://meetup.com/rustdc").unwrap();
        replacement.events.0[0].name = "  MID-MONTH   Rustful ".to_owned();
        incoming.add(replacement, Region::Virtual);

        let merged = current.merge(&incoming);
        let events = &merged.0[&Region::Virtual];
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0].events()[0].url(),
            &meetup_event("317182776").events()[0].url
        );
    }

    #[test]
    fn merge_deduplicates_incoming_events_without_existing_region() {
        let mut incoming = EventsByRegion::new();
        incoming.add(meetup_event("317182776"), Region::Virtual);
        incoming.add(meetup_event("fhvsztyjcpbwb"), Region::Virtual);

        let merged = EventsByRegion::new().merge(&incoming);
        assert_eq!(merged.0[&Region::Virtual].len(), 1);
        assert_eq!(merged.0[&Region::Virtual][0], meetup_event("317182776"));
    }

    #[test]
    fn meetup_fallback_requires_matching_date_title_and_group() {
        let original = meetup_event("old");
        let mut different_date = meetup_event("new");
        different_date.overview.date = EventDate::Date(jiff::civil::date(2024, 10, 26));
        let mut different_title = meetup_event("new");
        different_title.events.0[0].name = "Another event".to_owned();
        let mut different_group = meetup_event("new");
        different_group.overview.groups.0[0].url =
            Url::parse("https://www.meetup.com/other").unwrap();
        let mut non_meetup = meetup_event("new");
        non_meetup.events.0[0].url = Url::parse("https://example.com/event").unwrap();
        let mut cohosted = meetup_event("new");
        cohosted.events.0.push(cohosted.events.0[0].clone());

        for distinct in [
            different_date,
            different_title,
            different_group,
            non_meetup,
            cohosted,
        ] {
            let mut current = EventsByRegion::new();
            current.add(original.clone(), Region::Virtual);
            let mut incoming = EventsByRegion::new();
            incoming.add(distinct, Region::Virtual);
            assert_eq!(current.merge(&incoming).0[&Region::Virtual].len(), 2);
        }
    }

    #[test]
    fn same_url_updates_survive_title_and_date_changes() {
        let mut current = EventsByRegion::new();
        current.add(meetup_event("same"), Region::Virtual);
        let mut replacement = meetup_event("same");
        replacement.events.0[0].name = "Rescheduled event".to_owned();
        replacement.overview.date = EventDate::Date(jiff::civil::date(2024, 11, 1));
        let mut incoming = EventsByRegion::new();
        incoming.add(replacement.clone(), Region::Virtual);

        let merged = current.merge(&incoming);
        assert_eq!(merged.0[&Region::Virtual].len(), 1);
        assert_eq!(
            merged.0[&Region::Virtual][0].to_string(),
            replacement.to_string()
        );
    }

    #[test]
    fn merge_preserves_hybrid_listings_in_each_region() {
        let mut current = EventsByRegion::new();
        let mut incoming = EventsByRegion::new();
        for region in [Region::Virtual, Region::NorthAmerica] {
            let mut old = meetup_event("old");
            old.overview.location = EventLocation::Hybrid("Washington, DC, US".to_owned());
            let mut new = old.clone();
            new.events.0[0].url = meetup_event("new").events.0[0].url.clone();
            current.add(old, region);
            incoming.add(new, region);
        }
        let merged = current.merge(&incoming);
        for region in [Region::Virtual, Region::NorthAmerica] {
            assert_eq!(merged.0[&region].len(), 1);
            assert_eq!(merged.0[&region][0], meetup_event("new"));
        }
    }

    #[test]
    fn collected_event_uses_external_field_names() {
        let json = serde_json::to_value(collected_event()).unwrap();

        assert_eq!(json["virtual"], true);
        assert_eq!(json["hybrid"], false);
        assert!(json.get("is_virtual").is_none());
        assert!(json.get("is_hybrid").is_none());
    }

    #[test]
    fn collected_event_converts_to_domain_listing() {
        let listing = EventListing::try_from(collected_event()).unwrap();

        assert_eq!(listing.events()[0].name(), "Test Event");
        assert_eq!(
            listing.overview().date(),
            &EventDate::Date(jiff::civil::date(2024, 10, 25))
        );
        assert_eq!(
            listing.overview().location(),
            &EventLocation::VirtualWithLocation("Berlin, DE".to_owned())
        );
    }

    #[test]
    fn virtual_collected_event_can_omit_a_location() {
        let mut collected = collected_event();
        collected.location.clear();

        let listing = EventListing::try_from(collected).unwrap();

        assert_eq!(listing.overview().location(), &EventLocation::Virtual);
    }

    #[test]
    fn invalid_collected_event_is_rejected_during_conversion() {
        let mut collected = collected_event();
        collected.url = "not-a-url".to_owned();

        assert!(matches!(
            EventListing::try_from(collected),
            Err(CollectedEventError::InvalidEventUrl(_))
        ));
    }
}

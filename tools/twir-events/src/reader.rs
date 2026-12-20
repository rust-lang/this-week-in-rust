use core::fmt;
use std::{borrow::Cow, ops::Range, str::FromStr};

use anyhow::Context;
use jiff::civil::Date;
use nom::{
    IResult, Parser,
    bytes::complete::{tag, take_until, take_while1},
    character::complete::char,
    combinator::opt,
    sequence::delimited,
};
use url::Url;

use crate::{
    edit::SourceSpan,
    events::{EventDate, EventGroup, EventLocation, EventOverview, Events, MarkdownLink, Region},
};

const EVENTS_HEADER: &str = "## Upcoming Events";
const EVENTS_FOOTER: &str =
    "If you are running a Rust event please add it to the [calendar] to get";
const EVENTS_DATE_RANGE_PREFIX: &str = "Rusty Events between ";
const REGION_HEADER_PREFIX: &str = "### ";
const EVENT_OVERVIEW_PREFIX: &str = "* ";
const EVENT_LINKS_PREFIX: &str = "    * ";

/// High level error when reading lines from the newsletter
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineError {
    error: LineParseError,
    num: u64,
    raw: String,
}

impl std::fmt::Display for LineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "parse error: {}\nline #{}: '{}'",
            self.error, self.num, self.raw
        )
    }
}

impl std::error::Error for LineError {}

/// A single line from the newsletter with its parsed representation
/// Contains context useful for debugging if needed (like line number, raw line contents)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    line_num: u64,
    line_parsed: ParsedLine,
    line_raw: Cow<'a, str>,
    span: SourceSpan,
}

impl<'a> Line<'a> {
    pub fn to_owned(&self) -> Line<'static> {
        Line {
            line_num: self.line_num,
            line_parsed: self.line_parsed.clone(),
            line_raw: Cow::Owned(self.line_raw.clone().into_owned()),
            span: self.span.clone(),
        }
    }

    pub fn num(&self) -> u64 {
        self.line_num
    }

    pub fn parsed(&self) -> &ParsedLine {
        &self.line_parsed
    }

    pub fn raw(&self) -> &Cow<'a, str> {
        &self.line_raw
    }

    /// The line's absolute byte range, including its trailing newline when present.
    pub fn span(&self) -> &SourceSpan {
        &self.span
    }
}

impl std::fmt::Display for Line<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "line #{}, type '{}': '{}'",
            self.line_num, self.line_parsed, self.line_raw
        )
    }
}

/// A recognized category of line in the events section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParsedLineKind {
    EventsDateRange,
    RegionHeader,
    EventOverview,
    EventLinks,
}

impl fmt::Display for ParsedLineKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::EventsDateRange => "events date range",
            Self::RegionHeader => "region header",
            Self::EventOverview => "event overview",
            Self::EventLinks => "event links",
        };
        f.write_str(name)
    }
}

/// An error when attempting to parse a raw line
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineParseError {
    InvalidLine {
        kind: ParsedLineKind,
        source: Box<LineParseError>,
    },
    InvalidDate(String),
    InvalidUrl(url::ParseError),
    ParseFailed(String),
}

impl LineParseError {
    fn in_line(self, kind: ParsedLineKind) -> Self {
        Self::InvalidLine {
            kind,
            source: Box::new(self),
        }
    }
}

impl From<url::ParseError> for LineParseError {
    fn from(value: url::ParseError) -> Self {
        Self::InvalidUrl(value)
    }
}

impl From<nom::Err<nom::error::Error<&str>>> for LineParseError {
    fn from(value: nom::Err<nom::error::Error<&str>>) -> Self {
        match value {
            nom::Err::Error(e) | nom::Err::Failure(e) => {
                Self::ParseFailed(format!("nom failed to parse: {e}"))
            }
            nom::Err::Incomplete(_) => Self::ParseFailed("incomplete input".to_string()),
        }
    }
}

impl fmt::Display for LineParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LineParseError::InvalidLine { kind, source } => {
                write!(f, "invalid {kind}: {source}")
            }
            LineParseError::InvalidDate(e) => write!(f, "invalid date: {e}"),
            LineParseError::InvalidUrl(e) => write!(f, "invalid url: {e}"),
            LineParseError::ParseFailed(e) => write!(f, "failed to parse line: {e}"),
        }
    }
}

impl std::error::Error for LineParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidLine { source, .. } => Some(source),
            Self::InvalidUrl(error) => Some(error),
            Self::InvalidDate(_) | Self::ParseFailed(_) => None,
        }
    }
}

/// A parsed line, these are the lines we expect to see in the event section, lines in other sections will probably fail to parse
/// in most situations
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsedLine {
    /// A newline
    Newline,
    /// The date range in the events section, "Rusty Events between..."
    EventsDateRange { start: Date, end: Date },
    /// Header of a section, we use these for the regions, like "### Virtual", "### Asia"...
    RegionHeader(Region),
    /// First line of an event with the date, location, and group link "* 2024-10-24 | Virtual | [Women in Rust]..."
    EventOverview(EventOverview),
    /// Event name and link to specific event " * [**Part 4 of 4 - Hackathon Showcase: Final Projects and Presentations**]..."
    EventLinks(Events),
}

impl FromStr for ParsedLine {
    type Err = LineParseError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        if line.is_empty() {
            return Ok(Self::Newline);
        }

        let (kind, result) = if let Some(input) = line.strip_prefix(EVENTS_DATE_RANGE_PREFIX) {
            (
                ParsedLineKind::EventsDateRange,
                parse_events_date_range(input),
            )
        } else if let Some(input) = line.strip_prefix(REGION_HEADER_PREFIX) {
            (ParsedLineKind::RegionHeader, parse_region_header(input))
        } else if let Some(input) = line.strip_prefix(EVENT_LINKS_PREFIX) {
            (ParsedLineKind::EventLinks, parse_event_links_line(input))
        } else if let Some(input) = line.strip_prefix(EVENT_OVERVIEW_PREFIX) {
            (
                ParsedLineKind::EventOverview,
                parse_event_overview_line(input),
            )
        } else {
            return Err(LineParseError::ParseFailed(format!(
                "unrecognized line: {line}"
            )));
        };

        result.map_err(|error| error.in_line(kind))
    }
}

fn parse_events_date_range(input: &str) -> Result<ParsedLine, LineParseError> {
    let (input, start) = parse_date(input)?;
    let (input, _) = tag(" - ")(input)?;
    let (_, end) = parse_date(input)?;
    Ok(ParsedLine::EventsDateRange { start, end })
}

fn parse_region_header(input: &str) -> Result<ParsedLine, LineParseError> {
    let region = input
        .parse::<Region>()
        .map_err(LineParseError::ParseFailed)?;
    Ok(ParsedLine::RegionHeader(region))
}

fn parse_event_overview_line(input: &str) -> Result<ParsedLine, LineParseError> {
    let (input, date) = parse_event_date(input)?;
    let (input, _) = tag(" | ")(input)?;
    let (input, location) = parse_location(input)?;
    let (mut remaining, _) = tag(" | ")(input)?;

    let mut groups = Vec::new();
    let (input, group) = parse_md_link(remaining)?;
    groups.push(EventGroup::from(group));
    remaining = input;

    while let (input, Some(_)) = opt(tag(" + ")).parse(remaining)? {
        let (input, group) = parse_md_link(input)?;
        groups.push(EventGroup::from(group));
        remaining = input;
    }

    let overview = EventOverview::new(date, location, groups.into());
    Ok(ParsedLine::EventOverview(overview))
}

fn parse_event_links_line(mut input: &str) -> Result<ParsedLine, LineParseError> {
    let mut events = Vec::new();
    loop {
        let (remaining, link) = parse_md_link(input)?;
        if !link.label().starts_with("**") || !link.label().ends_with("**") {
            return Err(LineParseError::ParseFailed(
                "event link is not bold".to_owned(),
            ));
        }
        events.push(link.into());

        if remaining.trim().is_empty() {
            return Ok(ParsedLine::EventLinks(events.into()));
        }
        input = remaining.strip_prefix(" + ").ok_or_else(|| {
            LineParseError::ParseFailed("expected ' + ' between event links".to_owned())
        })?;
    }
}

impl fmt::Display for ParsedLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ParsedLine::Newline => "Newline",
            ParsedLine::EventsDateRange { start, end } => {
                &format!("EventsDateRange ({start} - {end})")
            }
            ParsedLine::RegionHeader(region) => &format!("RegionHeader ({region})"),
            ParsedLine::EventOverview(overview) => &format!("EventOverview ({overview})"),
            ParsedLine::EventLinks(events) => &format!("EventLinks ({events})"),
        };
        write!(f, "{s}")
    }
}

/// Parse a date like "2024-10-24"
fn parse_date(input: &str) -> Result<(&str, Date), LineParseError> {
    let (input, date) = take_while1(|c: char| c.is_ascii_digit() || c == '-')(input)?;
    let date = Date::strptime("%Y-%m-%d", date)
        .map_err(|error| LineParseError::InvalidDate(error.to_string()))?;
    Ok((input, date))
}

/// Parse an EventDate that can either be a single date like "2024-10-24", or a range like "2024-10-24 - 2024-10-27"
fn parse_event_date(input: &str) -> Result<(&str, EventDate), LineParseError> {
    let (input, start) = parse_date(input)?;

    if let (input, Some(_)) = opt(tag(" - ")).parse(input)? {
        let (input, end) = parse_date(input)?;
        return Ok((input, EventDate::DateRange { start, end }));
    }

    Ok((input, EventDate::Date(start)))
}

/// Parse an EventLocation like "Virtual", "Virtual (Seattle, WA, US)", "Hamburg, DE", etc.
fn parse_location(input: &str) -> Result<(&str, EventLocation), LineParseError> {
    let mut location_in_parens = delimited(tag(" ("), take_until(")"), char(')'));

    // virtual events first, we expect them either with our without dates, like "Virtual" or "Virtual (Berlin, DE)"
    if let (input, Some(_)) = opt(tag("Virtual")).parse(input)? {
        let (input, location) = opt(location_in_parens).parse(input)?;
        return match location {
            Some(loc) => Ok((input, EventLocation::VirtualWithLocation(loc.to_owned()))),
            None => Ok((input, EventLocation::Virtual)),
        };
    }

    // hybrid events, expect them like "Hybrid (Berlin, DE)"
    if let (input, Some(_)) = opt(tag("Hybrid")).parse(input)? {
        let (input, location) = location_in_parens.parse(input)?;
        return Ok((input, EventLocation::Hybrid(location.to_owned())));
    }

    // otherwise the event is just in person, so take everything up to the pipe delimiter
    let (input, location) = take_until(" |")(input)?;

    Ok((input, EventLocation::InPerson(location.to_owned())))
}

/// Parse a markdown link, like "[Rust ATX](https://www.meetup.com/rust-atx/)"
fn parse_md_link(input: &str) -> Result<(&str, MarkdownLink), LineParseError> {
    let (input, _) = char('[').parse(input)?;
    let (input, label) = parse_balanced(input, '[', ']')?;
    let (input, _) = char(']').parse(input)?;

    let (input, _) = char('(').parse(input)?;
    let (input, url) = parse_balanced(input, '(', ')')?;
    let (input, _) = char(')').parse(input)?;

    let url = Url::parse(url)?;
    Ok((input, MarkdownLink::new(label.to_owned(), url)))
}

fn parse_balanced(input: &str, open: char, close: char) -> IResult<&str, &str> {
    let mut depth = 0;

    for (i, c) in input.char_indices() {
        match c {
            c if c == open => depth += 1,
            c if c == close && depth > 0 => depth -= 1,
            c if c == close && depth == 0 => {
                return Ok((&input[i..], &input[..i]));
            }
            _ => {}
        }
    }

    Err(nom::Err::Error(nom::error::Error::new(
        input,
        nom::error::ErrorKind::TakeUntil,
    )))
}

/// An iterator over the newsletter, reads each line one by one and attempts to parse it into one of the parsed types we care about
/// for the event section
#[derive(Debug)]
pub struct Reader<'a> {
    contents: &'a str,
    current_line_num: u64,
    current_offset: usize,
}

impl<'a> Reader<'a> {
    pub fn new(contents: &'a str, start_line_num: u64) -> Self {
        Self::with_offset(contents, start_line_num, 0)
    }

    fn with_offset(contents: &'a str, start_line_num: u64, start_offset: usize) -> Self {
        Self {
            contents,
            current_line_num: start_line_num,
            current_offset: start_offset,
        }
    }

    pub fn end_offset(&self) -> usize {
        self.current_offset + self.contents.len()
    }
}

impl<'a> Iterator for Reader<'a> {
    type Item = Result<Line<'a>, LineError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.contents.is_empty() {
            return None;
        }

        self.current_line_num += 1;

        let (line, bytes_consumed) = match self.contents.find('\n') {
            Some(offset) => {
                let line = &self.contents[..offset];
                self.contents = &self.contents[offset + 1..];
                (line, offset + 1)
            }
            None => {
                let line = std::mem::take(&mut self.contents);
                (line, line.len())
            }
        };
        let span = SourceSpan::new(self.current_offset, self.current_offset + bytes_consumed);
        self.current_offset += bytes_consumed;

        Some(match line.parse::<ParsedLine>() {
            Ok(line_type) => Ok(Line {
                line_num: self.current_line_num,
                line_parsed: line_type,
                line_raw: Cow::Borrowed(line),
                span,
            }),
            Err(e) => Err(LineError {
                error: e,
                num: self.current_line_num,
                raw: line.to_owned(),
            }),
        })
    }
}

/// The upcoming-events section within a full TWIR document.
#[derive(Debug)]
pub struct EventsSection<'a> {
    document: &'a str,
    body_range: Range<usize>,
    start_line: u64,
}

impl<'a> EventsSection<'a> {
    pub fn find(document: &'a str) -> anyhow::Result<Self> {
        let header_start = document
            .find(EVENTS_HEADER)
            .with_context(|| format!("header '{EVENTS_HEADER}' not found"))?;
        let header_end = header_start + EVENTS_HEADER.len();
        let body_start = header_end + usize::from(document[header_end..].starts_with('\n'));

        let footer_offset = document[body_start..]
            .find(EVENTS_FOOTER)
            .with_context(|| format!("footer '{EVENTS_FOOTER}' not found"))?;
        let body_end = body_start + footer_offset;

        Ok(Self {
            document,
            body_range: body_start..body_end,
            start_line: document[..header_start].lines().count() as u64 + 1,
        })
    }

    pub fn reader(&self) -> Reader<'a> {
        Reader::with_offset(
            &self.document[self.body_range.clone()],
            self.start_line,
            self.body_range.start,
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use jiff::civil::date;

    fn assert_invalid_line_kind(line: &str, expected: ParsedLineKind) {
        let error = line.parse::<ParsedLine>().unwrap_err();
        assert!(
            matches!(&error, LineParseError::InvalidLine { kind, .. } if *kind == expected),
            "unexpected error for '{line}': {error}"
        );
    }

    // parse_date tests
    #[test]
    fn parse_date_valid() {
        for input in ["2024-02-09 | rest", "2024-2-9 | rest"] {
            let (remaining, parsed) = parse_date(input).unwrap();
            assert_eq!(parsed, date(2024, 2, 9));
            assert_eq!(remaining, " | rest");
        }
    }

    #[test]
    fn parse_date_invalid() {
        let result = parse_date("not-a-date");
        assert!(result.is_err());
    }

    // parse_event_date tests
    #[test]
    fn parse_event_date_single() {
        let (remaining, parsed) = parse_event_date("2024-10-24 | rest").unwrap();
        assert_eq!(parsed, EventDate::Date(date(2024, 10, 24)));
        assert_eq!(remaining, " | rest");
    }

    #[test]
    fn parse_event_date_range() {
        let (remaining, parsed) = parse_event_date("2024-10-24 - 2024-10-27 | rest").unwrap();
        assert_eq!(
            parsed,
            EventDate::DateRange {
                start: date(2024, 10, 24),
                end: date(2024, 10, 27),
            }
        );
        assert_eq!(remaining, " | rest");
    }

    // parse_location tests
    #[test]
    fn parse_location_virtual() {
        let (remaining, loc) = parse_location("Virtual | rest").unwrap();
        assert_eq!(loc, EventLocation::Virtual);
        assert_eq!(remaining, " | rest");
    }

    #[test]
    fn parse_location_virtual_with_location() {
        let (remaining, loc) = parse_location("Virtual (Seattle, WA, US) | rest").unwrap();
        assert_eq!(
            loc,
            EventLocation::VirtualWithLocation("Seattle, WA, US".to_string())
        );
        assert_eq!(remaining, " | rest");
    }

    #[test]
    fn parse_location_hybrid() {
        let (remaining, loc) = parse_location("Hybrid (Berlin, DE) | rest").unwrap();
        assert_eq!(loc, EventLocation::Hybrid("Berlin, DE".to_string()));
        assert_eq!(remaining, " | rest");
    }

    #[test]
    fn parse_location_in_person() {
        let (remaining, loc) = parse_location("Austin, TX, US | rest").unwrap();
        assert_eq!(loc, EventLocation::InPerson("Austin, TX, US".to_string()));
        assert_eq!(remaining, " | rest");
    }

    // parse_md_link tests
    #[test]
    fn parse_md_link_simple() {
        let (remaining, link) = parse_md_link("[Rust ATX](https://example.com/) more").unwrap();
        assert_eq!(link.label(), "Rust ATX");
        assert_eq!(remaining, " more");
    }

    #[test]
    fn parse_md_link_nested_brackets() {
        let (remaining, link) =
            parse_md_link("[Label [with] brackets](https://example.com/)").unwrap();
        assert_eq!(link.label(), "Label [with] brackets");
        assert_eq!(remaining, "");
    }

    #[test]
    fn parse_md_link_nested_parens_in_url() {
        let (remaining, link) =
            parse_md_link("[Label](https://example.com/path_(with_parens)/)").unwrap();
        assert_eq!(link.label(), "Label");
        assert_eq!(remaining, "");
    }

    // ParsedLine::from_str tests
    #[test]
    fn parsed_line_newline() {
        let parsed = "".parse::<ParsedLine>().unwrap();
        assert_eq!(parsed, ParsedLine::Newline);
    }

    #[test]
    fn parsed_line_events_date_range() {
        let parsed = "Rusty Events between 2024-10-23 - 2024-11-20 🦀"
            .parse::<ParsedLine>()
            .unwrap();
        match parsed {
            ParsedLine::EventsDateRange { start, end } => {
                assert_eq!(start, date(2024, 10, 23));
                assert_eq!(end, date(2024, 11, 20));
            }
            _ => panic!("expected EventsDateRange"),
        }
    }

    #[test]
    fn malformed_events_date_ranges_fail() {
        for line in [
            "Rusty Events between 2024-13-40 - 2024-11-20 🦀",
            "Rusty Events between 2024-10-23 / 2024-11-20 🦀",
        ] {
            assert_invalid_line_kind(line, ParsedLineKind::EventsDateRange);
        }
    }

    #[test]
    fn parsed_line_region_header() {
        let parsed = "### Virtual".parse::<ParsedLine>().unwrap();
        assert_eq!(parsed, ParsedLine::RegionHeader(Region::Virtual));

        let parsed = "### North America".parse::<ParsedLine>().unwrap();
        assert_eq!(parsed, ParsedLine::RegionHeader(Region::NorthAmerica));
    }

    #[test]
    fn unknown_region_header_fails() {
        assert_invalid_line_kind("### Atlantis", ParsedLineKind::RegionHeader);
    }

    #[test]
    fn parsed_line_event_overview() {
        let line =
            "* 2024-10-24 | Virtual | [Women in Rust](https://www.meetup.com/women-in-rust/)";
        let parsed = line.parse::<ParsedLine>().unwrap();
        match parsed {
            ParsedLine::EventOverview(overview) => {
                assert_eq!(*overview.date(), EventDate::Date(date(2024, 10, 24)));
                assert_eq!(*overview.location(), EventLocation::Virtual);
                assert_eq!(overview.groups().len(), 1);
            }
            _ => panic!("expected EventOverview"),
        }
    }

    #[test]
    fn malformed_event_overviews_fail() {
        for line in [
            "* not-a-date | Virtual | [Test Group](https://example.com/)",
            "* 2024-10-24 Virtual [Test Group](https://example.com/)",
            "* 2024-10-24 | Virtual | [Test Group](not-a-url)",
        ] {
            assert_invalid_line_kind(line, ParsedLineKind::EventOverview);
        }
    }

    #[test]
    fn parsed_line_event_overview_multiple_groups() {
        let line = "* 2024-11-07 | Virtual (Berlin, DE) | [OpenTechSchool Berlin](https://berline.rs/) + [Rust Berlin](https://www.meetup.com/rust-berlin/)";
        let parsed = line.parse::<ParsedLine>().unwrap();
        match parsed {
            ParsedLine::EventOverview(overview) => {
                assert_eq!(overview.groups().len(), 2);
            }
            _ => panic!("expected EventOverview"),
        }
    }

    #[test]
    fn parsed_line_event_links() {
        let line =
            "    * [**Hackathon Showcase**](https://www.meetup.com/women-in-rust/events/123/)";
        let parsed = line.parse::<ParsedLine>().unwrap();
        match parsed {
            ParsedLine::EventLinks(events) => {
                assert_eq!(events.len(), 1);
            }
            _ => panic!("expected EventLinks"),
        }
    }

    #[test]
    fn parsed_line_preserves_multiple_event_links_in_order() {
        let line = "    * [**Talk + Q&A**](https://example.com/talk) + [**Workshop**](https://example.com/workshop)";
        let ParsedLine::EventLinks(events) = line.parse().unwrap() else {
            panic!("expected EventLinks");
        };
        assert_eq!(events.to_string(), line.trim_start_matches("    * "));
    }

    #[test]
    fn malformed_event_links_fail() {
        for line in [
            "    * [Not Bold](https://example.com/)",
            "    * [**Missing URL**]()",
            "    * [**Invalid URL**](not-a-url)",
            "    * [**Talk**](https://example.com/talk) + [Not Bold](https://example.com/workshop)",
            "    * [**Talk**](https://example.com/talk) + [**Invalid URL**](not-a-url)",
            "    * [**Talk**](https://example.com/talk) +",
            "    * [**Talk**](https://example.com/talk) [**Workshop**](https://example.com/workshop)",
        ] {
            assert_invalid_line_kind(line, ParsedLineKind::EventLinks);
        }
    }

    // Reader tests
    #[test]
    fn events_section_creates_reader_with_document_line_numbers() {
        let document = concat!(
            "Title: Test\n",
            "## Upcoming Events\n",
            "\n",
            "Rusty Events between 2024-10-23 - 2024-11-20 🦀\n",
            "If you are running a Rust event please add it to the [calendar] to get\n",
        );
        let section = EventsSection::find(document).unwrap();
        let mut reader = section.reader();

        let blank_line = reader.next().unwrap().unwrap();
        assert_eq!(blank_line.num(), 3);
        assert_eq!(blank_line.parsed(), &ParsedLine::Newline);
        assert_eq!(
            &document[blank_line.span().start()..blank_line.span().end()],
            "\n"
        );

        let date_range = reader.next().unwrap().unwrap();
        assert_eq!(date_range.num(), 4);
        assert!(matches!(
            date_range.parsed(),
            ParsedLine::EventsDateRange { .. }
        ));

        assert!(reader.next().is_none());
    }

    #[test]
    fn events_section_requires_footer() {
        let document = "## Upcoming Events\n";
        let error = EventsSection::find(document).unwrap_err();
        assert!(error.to_string().contains(EVENTS_FOOTER));
    }
}

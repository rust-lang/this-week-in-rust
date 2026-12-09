Title: This Week in Rust 681
Number: 681
Date: 2026-12-09
Category: This Week in Rust

Hello and welcome to another issue of *This Week in Rust*!
[Rust](https://www.rust-lang.org/) is a programming language empowering everyone to build reliable and efficient software.
This is a weekly summary of its progress and community.
Want something mentioned? Tag us at
[@thisweekinrust.bsky.social](https://bsky.app/profile/thisweekinrust.bsky.social) on Bluesky or
[@ThisWeekinRust](https://mastodon.social/@thisweekinrust) on mastodon.social, or
[send us a pull request](https://github.com/rust-lang/this-week-in-rust).
Want to get involved? [We love contributions](https://github.com/rust-lang/rust/blob/main/CONTRIBUTING.md).

*This Week in Rust* is openly developed [on GitHub](https://github.com/rust-lang/this-week-in-rust) and archives can be viewed at [this-week-in-rust.org](https://this-week-in-rust.org/).
If you find any errors in this week's issue, [please submit a PR](https://github.com/rust-lang/this-week-in-rust/pulls).

Want TWIR in your inbox? [Subscribe here](https://this-week-in-rust.us11.list-manage.com/subscribe?u=fd84c1c757e02889a9b08d289&id=0ed8b72485).

## Updates from Rust Community

<!--

Dear community contributors:
Please read README.md for guidance on submissions.
Each submitted link should be of the form:

* [Title of the linked Page](https://example.com/my_article)

If you add a link to a non-text content please prefix it with `[video]` or `[audio]`:

* [video] [Title of the linked video](https://example.com/my_video_article)
* [audio] [Title of the linked audio file](https://example.com/my_podcast)

If you don't know which category to use, feel free to submit a PR anyway
and just ask the editors to select the category.

-->

### Official

### Foundation

### Newsletters

### Project/Tooling Updates

<!-- IMPORTANT NOTE: We are no longer accepting pull request submissions for the Project/Tooling Updates section.
See here for details: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observations/Thoughts

### Rust Walkthroughs

### Research

### Miscellaneous

## Crate of the Week

This week's crate is [rateguard](https://github.com/donmiro/rateguard), a fast distributed rate limiter.

Thanks to [Vladimir Konov​]https://users.rust-lang.org/t/crate-of-the-week/2704/1735) for the self-suggestion!

[Please submit your suggestions and votes for next week][submit_crate]!

[submit_crate]: https://users.rust-lang.org/t/crate-of-the-week/2704

## Calls for Testing
An important step for RFC implementation is for people to experiment with the
implementation and give feedback, especially before stabilization.

If you are a feature implementer and would like your RFC to appear in this list, add a
`call-for-testing` label to your RFC along with a comment providing testing instructions and/or
guidance on which aspect(s) of the feature need testing.

<!-- If there are new CfT items this week, include:

  [Repo Name](Repo URL)
    * [<Feature name>](<Feature URL>)
        * [Testing steps](<Testing Steps URL>)

  - and make note in the item so the authors know to remove the `call-for-testing` label:
This RFC will appear in the **Call for Testing** section of the next issue (#) of This Week in Rust (TWiR).
You may remove the `call-for-testing` label.  Please feel free to leave the `call-for-testing` label in place if you would like this RFC to appear again in another issue of TWiR.

  - where `Repo Name` and `Repo URL` are one of:
[Rust](https://github.com/rust-lang/rust/labels/call-for-testing),
[Rust language RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing),
[Cargo](https://github.com/rust-lang/cargo/labels/call-for-testing) or
[Rustup](https://github.com/rust-lang/rustup/labels/call-for-testing)

  - and `Testing steps` points directly to the procedures the item wants users to exercise.

  - For all `Repo Names` with no new CfT items this week: use (removing the repos for which new
     CfT items did appear, of course)

* *No calls for testing were issued this week by
  [Rust](https://github.com/rust-lang/rust/labels/call-for-testing),
  [Rust language RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing),
  [Cargo](https://github.com/rust-lang/cargo/labels/call-for-testing) or
  [Rustup](https://github.com/rust-lang/rustup/labels/call-for-testing).*
-->

[Let us know](https://github.com/rust-lang/this-week-in-rust/issues) if you would like your feature to be tracked as a part of this list.

### [RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing)

### [Rust](https://github.com/rust-lang/rust/labels/call-for-testing)

### [Rustup](https://github.com/rust-lang/rustup/labels/call-for-testing)

If you are a feature implementer and would like your RFC to appear on the above list, add the new `call-for-testing`
label to your RFC along with a comment providing testing instructions and/or guidance on which aspect(s) of the feature
need testing.

## Call for Participation - Events

Are you a new or experienced speaker looking for a place to share something cool? This section highlights events that are being planned and are accepting submissions to join their event as a speaker.

<!-- CFPs go here, use this format: * [**event name**](URL to CFP)| Date CFP closes in YYYY-MM-DD | city,state,country | Date of event in YYYY-MM-DD -->
<!-- or if none - *No Calls for papers or presentations were submitted this week.* -->

If you are an event organizer hoping to expand the reach of your event, please submit a link to the website through a [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) or by reaching out on [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) or [Mastodon](https://mastodon.social/@thisweekinrust)!

## Updates from the Rust Project

641 pull requests were [merged in the last week][merged]

[merged]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-01..2026-12-08

#### Compiler
* [add `Wrap` MIR projection](https://github.com/rust-lang/rust/pull/166666)
* [check for no bound vars earlier to skip some work to anonymize](https://github.com/rust-lang/rust/pull/166934)
* [check privacy in anon const bodies](https://github.com/rust-lang/rust/pull/166791)
* [debuginfo: Optimize MSVC `enum` visualizer](https://github.com/rust-lang/rust/pull/166015)
* [offload: handle ABI-ignored arguments in kernel lowering](https://github.com/rust-lang/rust/pull/166970)
* [offload: support launch in lib](https://github.com/rust-lang/rust/pull/166576)
* [optimize `fold_list`/`try_fold_list`](https://github.com/rust-lang/rust/pull/166972)
* [perf: inline hottest bits of `InferCtxt::shallow_resolve`](https://github.com/rust-lang/rust/pull/167007)
* [perf: remove cache in `Marker`](https://github.com/rust-lang/rust/pull/166610)
* [reject Reborrow impls on types with &'static mut fields](https://github.com/rust-lang/rust/pull/165006)
* [remove the SVH from the working directory name](https://github.com/rust-lang/rust/pull/167025)
* [shrink `collect_and_apply`](https://github.com/rust-lang/rust/pull/167027)
* [stabilize `-Znext-solver=globally`](https://github.com/rust-lang/rust/pull/164209)
* [support leak check for new style region constraint](https://github.com/rust-lang/rust/pull/164350)
* [`trait_selection`: Restore type-op solver constraints](https://github.com/rust-lang/rust/pull/163936)

#### Library
* [add `FileExt::set_nonblocking` and `OpenOptionsExt::nonblocking`](https://github.com/rust-lang/rust/pull/166774)
* [expose the lower bound of multibyte characters](https://github.com/rust-lang/rust/pull/166694)
* [fast-path integral formatting without padding or prefixes](https://github.com/rust-lang/rust/pull/166692)
* [fix `Cycle::size_hint` for clones that differ from the original](https://github.com/rust-lang/rust/pull/166593)
* [fix interaction between `io::copy` and `Seek` on `Take`](https://github.com/rust-lang/rust/pull/167059)
* [make `Instant` a signed `Duration` on all platforms](https://github.com/rust-lang/rust/pull/158368)
* [optimize `Layout::repeat_packed`](https://github.com/rust-lang/rust/pull/166896)
* [optimize `PathKind::extend`](https://github.com/rust-lang/rust/pull/166964)
* [widen `isize` to a signed type in `carrying_mul_add` fallback](https://github.com/rust-lang/rust/pull/166861)

#### Cargo
* [`timings`: stabilize `-Zmem-stats`](https://github.com/rust-lang/cargo/pull/17826)
* [`compile`: On Mac, hardlink artifacts instead of copy](https://github.com/rust-lang/cargo/pull/17847)
* [add jemalloc feature to use jemalloc as cargo's memory allocator](https://github.com/rust-lang/cargo/pull/17851)
* [add support for build-dir artifact duplication](https://github.com/rust-lang/cargo/pull/17512)
* [replace git2 oid](https://github.com/rust-lang/cargo/pull/17848)
* [take unit locks for build script units](https://github.com/rust-lang/cargo/pull/17835)

#### Rustdoc
* [correctly concatenate parts of the doctests to not break the line offset](https://github.com/rust-lang/rust/pull/166873)
* [improve display of tuples in rendered HTML](https://github.com/rust-lang/rust/pull/167113)

#### Rustfmt
* [fix incorrect whitespace modifications to non-rust code blocks](https://github.com/rust-lang/rustfmt/pull/6615)
* [fix wrong arg to cargo version](https://github.com/rust-lang/rustfmt/pull/7289)
* [fix: don't collapse `StructRest::Base` with `ast::ExprKind::Range(None, _, _)`](https://github.com/rust-lang/rustfmt/pull/7299)
* [lint: run rustfmt for line in test](https://github.com/rust-lang/rustfmt/pull/7286)
* [properly gate style edition 2027 config value](https://github.com/rust-lang/rustfmt/pull/7271)

#### Clippy
* [`absolute_paths`: do not lint paths in nested `UseTree`s](https://github.com/rust-lang/rust-clippy/pull/18164)
* [`unused_async_trait_impl`: don't lint inherent methods](https://github.com/rust-lang/rust-clippy/pull/17970)
* [`vec_init_then_push`: don't suggest `mut` in the assignment form](https://github.com/rust-lang/rust-clippy/pull/18192)
* [add an option to ignore single line closures for `implicit_return`](https://github.com/rust-lang/rust-clippy/pull/18050)
* [fix `default_numeric_fallback` for named `enum` variant fields](https://github.com/rust-lang/rust-clippy/pull/18177)
* [fix `just_underscores_and_digits` lint attribute handling](https://github.com/rust-lang/rust-clippy/pull/17852)

#### Rust-Analyzer
* [avoid panic in struct/tuple assists when macro expands usage twice](https://github.com/rust-lang/rust-analyzer/pull/22586)
* [do not exclude non-visible sub items](https://github.com/rust-lang/rust-analyzer/pull/23692)
* [don't offer `unwrap_type_to_generic_arg` on trait references](https://github.com/rust-lang/rust-analyzer/pull/23774)
* [fix event loop panic due to library files](https://github.com/rust-lang/rust-analyzer/pull/23728)
* [fix Find All References on private functions in `include!` files](https://github.com/rust-lang/rust-analyzer/pull/23790)
* [resolve path to skip traits in `unwrap_type_to_generic_arg`](https://github.com/rust-lang/rust-analyzer/pull/23775)
* [macros: port to syn 3 and synstructure 0.14](https://github.com/rust-lang/rust-analyzer/pull/23760)
* [show outdated toolchain message as a non-modal notification](https://github.com/rust-lang/rust-analyzer/pull/23627)

### Rust Compiler Performance Triage

<!-- Perf results go here -->

### [Approved RFCs](https://github.com/rust-lang/rfcs/commits/master)

Changes to Rust follow the Rust [RFC (request for comments) process](https://github.com/rust-lang/rfcs#rust-rfcs). These
are the RFCs that were approved for implementation this week:

<!-- Use either
* [Item title](Item URL)
  - or
* *No RFCs were approved this week.*
-->

### Final Comment Period

Every week, [the team](https://www.rust-lang.org/team.html) announces the 'final comment period' for RFCs and key PRs
which are reaching a decision. Express your opinions now.

#### Tracking Issues & PRs
<!-- Either remove the group from the "No Items Entered Final Comment Period this week for" section
     and add the item(s) which entered Final comment period:
##### [Group](Group URL)
* [Item title](Item URL)
  - for `disposition-merge` `final-comment-period` items, or
* [disposition: postpone]
  - for `disposition-postpone` `final-comment-period` items, or
* [disposition: close]
  - for `disposition-close` `final-comment-period` items,
* [disposition: unspecified]
  - when `disposition` is unspecified or ensure the group is a part of the
     "No Items Entered Final Comment Period this week for" section
*No Items entered Final Comment Period this week for
  [Rust RFCs](https://github.com/rust-lang/rfcs/labels/final-comment-period),
  [Cargo](https://github.com/rust-lang/cargo/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc),
  [Compiler Team](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20%20label%3Afinal-comment-period) [(MCPs only)](https://forge.rust-lang.org/compiler/mcp.html),
  [Language Team](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc+),
  [Language Reference](https://github.com/rust-lang/reference/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc),
  [Leadership Council](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period) or
  [Unsafe Code Guidelines](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc).*

Let us know if you would like your PRs, Tracking Issues or RFCs to be tracked as a part of this list.
-->

#### [New and Updated RFCs](https://github.com/rust-lang/rfcs/pulls)
<!-- Use either
* [Item title](Item URL)
  - for new items, or
* [updated] [Item title](Item URL)
  - for updated items, or
* *No New or Updated RFCs were created this week.*
-->

<!-- Sample commit message
Update CFT, FCP, MCP and RFC sections for TWiR-xxx
-->

## Upcoming Events

Rusty Events between 2026-12-09 - 2027-01-06 🦀

### Virtual
* 2026-12-02 | Virtual (Cardiff, GB) | [Rust and C++ Cardiff](https://www.meetup.com/rust-and-c-plus-plus-in-cardiff/events/)
    * [**Operating Systems Book Club: Swapping Policies & Complete VM Systems**](https://www.meetup.com/rust-and-c-plus-plus-in-cardiff/events/317485117/)
* 2026-12-02 | Virtual (Indianapolis, IN, US) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - with Social Distancing**](https://www.meetup.com/indyrs/events/317404144/)
* 2026-12-03 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/316907782/)
* 2026-12-04 | Hybrid (Moscow, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-05 | Virtual (Charlottesville, VA, US) | [Charlottesville Rust Meetup](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Entities, Components, and Systems: How Bevy Games Work**](https://www.meetup.com/charlottesville-rust-meetup/events/317399385/)
* 2026-12-06 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331278/)
* 2026-12-08 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Second Tuesday**](https://www.meetup.com/dallasrust/events/310254767/)
* 2026-12-08 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust/events/)
    * [**👋 Community Catch Up with Jana & Mara from RustWeek**](https://www.meetup.com/women-in-rust/events/316993086/)
* 2026-12-12 | Virtual (Charlottesville, VA, US) | [Charlottesville Rust Meetup](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Building a Game with Rust and Bevy: Putting It All Together**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
* 2026-12-12 | Hybrid (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Hybrid (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12 | Hybrid (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
* 2026-12-15 | Virtual (Washington, DC, US) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Mid-month Rustful**](https://www.meetup.com/rustdc/events/316916636/)
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-17 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328457/)
* 2026-12-20 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust/events/)
    * [**Rust Deep Learning: Third Sunday**](https://www.meetup.com/dallasrust/events/316563036/)
* 2026-12-22 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust/events/)
    * [**Fourth Tuesday Rust Bookclub**](https://www.meetup.com/dallasrust/events/310254766/)
* 2026-12-28 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Monthly Town Hall**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)

### Asia
* 2026-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**December 2026 Rustacean Meetup**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12 | Shah Alam, MY | [Rust Malaysia Meetup](https://discord.gg/Uz88bnZA3B)
    * [**Year End Hack (Rust Meetup December 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europe
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**From Curiosity to Capability: Build Your Own Device Swarm**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-02 | Köln, DE | [Rust Cologne](https://www.meetup.com/rust-cologne-bonn/events/)
    * [**Rust in December: Streaming Glühwein**](https://www.meetup.com/rustcologne/events/317564826/)
* 2026-12-03 | Oxford, GB | [Oxford ACCU/Rust Meetup.](https://www.meetup.com/oxford-rust-meetup-group/events/)
    * [**Don't Just Unwrap Them: Navigating `Result<Gift, Grinch>`**](https://www.meetup.com/oxford-rust-meetup-group/events/317578580/)
* 2026-12-04 | Hybrid (Moscow, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-08 | Dresden, DE | [Rust Dresden](https://github.com/rust-dresden)
    * [**Meetup 4**](https://pretix.eu/rust-dresden/on-location-4/)
* 2026-12-08 | München, DE | [Rust Munich](https://www.meetup.com/rust-munich/events/)
    * [**Rust Munich 2026 / 4 - Hacking Evening**](https://www.meetup.com/rust-munich/events/317565563/)
* 2026-12-10 | Copenhagen, DK | [Copenhagen Rust Community](https://www.meetup.com/copenhagen-rust-community/events/)
    * [**Rust Hack Night #13: Advent of Code, sponsored by PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2026-12-10 | Geneva, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2026-12-22 | Leipzig, SN, DE | [Rust - Modern Systems Programming in Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/)
    * [**Topic TBD**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### North America
* 2026-12-03 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**December Monthly Social**](https://www.meetup.com/rust-montreal/events/317415310/)
* 2026-12-04 | New York, NY, US | [Rust NYC](https://www.meetup.com/rust-nyc)
    * [**Rust NYC: The UnConf 2026.**](https://www.meetup.com/rust-nyc/events/317259308/)
* 2026-12-04 | New York, NY, US | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**👋Women in Rust x Rust NYC UnConf 2026**](https://www.meetup.com/women-in-rust/events/317383331/)
* 2026-12-10 | Lehi, UT, US | [Utah Rust](https://www.meetup.com/utah-rust/events/)
    * [**Three for one Rust talk night!**](https://www.meetup.com/utah-rust/events/317606311/)
* 2026-12-15 | San Francisco, CA, US | [San Francisco Rust Study Group](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking in Person**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)

### South America
* 2026-12-12 | Hybrid (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Hybrid (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12 | Hybrid (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Tucumán**](https://luma.com/6qoek9ub)

If you are running a Rust event please add it to the [calendar] to get
it mentioned here. Please remember to add a link to the event too.
Email the [Rust Community Team][community] for access.

[calendar]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[community]: mailto:community-team@rust-lang.org

## Jobs

Please see the latest [Who's Hiring thread on r/rust](INSERT_LINK_HERE)

# Quote of the Week

> IEEE-754's authors must have heard French mathematicians say "zero is both positive and negative" and concluded there must be two zeros.'

– [Tomek Czajka on rust-users](https://users.rust-lang.org/t/why-does-is-positive-for-a-integer-return-false-for-0/143785/23)

Thanks to [Jonas Fassbender](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1855) for the suggestion!

[Please submit quotes and vote for next week!](https://users.rust-lang.org/t/twir-quote-of-the-week/328)

This Week in Rust is edited by:

* [nellshamrell](https://github.com/nellshamrell)
* [llogiq](https://github.com/llogiq)
* [ericseppanen](https://github.com/ericseppanen)
* [extrawurst](https://github.com/extrawurst)
* [U007D](https://github.com/U007D)
* [mariannegoldin](https://github.com/mariannegoldin)
* [bdillo](https://github.com/bdillo)
* [opeolluwa](https://github.com/opeolluwa)
* [bnchi](https://github.com/bnchi)
* [KannanPalani57](https://github.com/KannanPalani57)
* [tzilist](https://github.com/tzilist)

*Email list hosting is sponsored by [The Rust Foundation](https://foundation.rust-lang.org/)*

<small>[Discuss on r/rust](REDDIT_LINK_HERE)</small>

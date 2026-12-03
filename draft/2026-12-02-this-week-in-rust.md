Title: This Week in Rust 680
Number: 680
Date: 2026-12-02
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

* [Try incoherent traits on stable Rust today with Context-Generic Programming (CGP)](https://contextgeneric.dev/blog/incoherent-rust-today/)

### Rust Walkthroughs

* [How to Eliminate "use xxx::prelude::*"](https://edvong.com/eliminate-prelude-imports/)
* [Where your stack lives can move a benchmark by 50%](https://heikoseeberger.de/2026-12-01-stack-position/)
* [Loco 1.3 for Laravel developers](https://dev.to/axvidev/loco-13-for-laravel-developers-sessions-retries-unique-jobs-and-notifications-side-by-side-4686)

### Research

### Miscellaneous

## Crate of the Week

This week's crate is [relativedelta](https://crates.io/crates/relativedelta), a crate for date rules, compatible with [jiff](https://crates.io/crates/jiff) and [time](https://crates.io/crates/time).

Thanks to [Tim Gorm Kaas-Rasmussen Olsen](https://users.rust-lang.org/t/crate-of-the-week/2704/1731) for the self-suggestion!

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

## Call for Participation; projects and speakers

### CFP - Projects

* [Special Update on this section](https://github.com/rust-lang/this-week-in-rust/issues/9074)

### CFP - Events

Are you a new or experienced speaker looking for a place to share something cool? This section highlights events that are being planned and are accepting submissions to join their event as a speaker.

<!-- CFPs go here, use this format: * [**event name**](URL to CFP)| Date CFP closes in YYYY-MM-DD | city,state,country | Date of event in YYYY-MM-DD -->
<!-- or if none - *No Calls for papers or presentations were submitted this week.* -->

If you are an event organizer hoping to expand the reach of your event, please submit a link to the website through a [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) or by reaching out on [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) or [Mastodon](https://mastodon.social/@thisweekinrust)!

## Updates from the Rust Project

667 pull requests were [merged in the last week][merged]

[merged]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-11-24..2026-12-01

#### Compiler
* [do not lint `drop_bounds`, `dyn_drop`, `trivial_bounds` and const param names on items from external macros](https://github.com/rust-lang/rust/pull/166634)
* [do not lint `non_camel_case_types`, `unused_parens`, `unused_braces` and `unused_qualifications` on items from external macros](https://github.com/rust-lang/rust/pull/166682)
* [few perf tweaks and cleanups in `simplify_cfg`](https://github.com/rust-lang/rust/pull/166720)
* [GPU offload: generic kernels in a lib](https://github.com/rust-lang/rust/pull/166061)
* [perf: improve looking up previously scanned items in dead-code](https://github.com/rust-lang/rust/pull/166264)
* [perf: remove cache in `TypeRelating`](https://github.com/rust-lang/rust/pull/166454)
* [rustc-lint: avoid allocation and Ident reconstruction in `find_duplicated_parameters`](https://github.com/rust-lang/rust/pull/166492)
* [store MIR statements in ThinVec](https://github.com/rust-lang/rust/pull/166759)

#### Library
* [core: constify the unstable `copy_from_str`](https://github.com/rust-lang/rust/pull/166488)
* [implement `OpenOptions::nofollow`](https://github.com/rust-lang/rust/pull/166355)
* [implement `Result::is_ok_or` and `Result::is_err_or`](https://github.com/rust-lang/rust/pull/166741)
* [optimize `ArrayWindows::nth`](https://github.com/rust-lang/rust/pull/166663)
* [perf: remove an unnecessary allocation from `char_iter.collect::<String>()`](https://github.com/rust-lang/rust/pull/166729)
* [remove `Box::into_boxed_slice`](https://github.com/rust-lang/rust/pull/166556)
* [share retain implementation between Vec and VecDeque](https://github.com/rust-lang/rust/pull/164252)
* [time: add `Duration` extractors for units larger than second](https://github.com/rust-lang/rust/pull/165624)

#### Cargo
* [clean: Don't double count hardlinks when actually cleaning](https://github.com/rust-lang/cargo/pull/17805)
* [git: check out with CLI via `-Zgit=checkout`](https://github.com/rust-lang/cargo/pull/17813)
* [git: run gc in foreground to avoid race](https://github.com/rust-lang/cargo/pull/17818)
* [profiles: line-tables-only on nightly only](https://github.com/rust-lang/cargo/pull/17797)
* [script: Skip a UTF-8 BOM before parsing the frontmatter](https://github.com/rust-lang/cargo/pull/17806)
* [drop support for old `build-dir` layout](https://github.com/rust-lang/cargo/pull/17827)
* [config: delegate `Definition` origin to `Origin` and precedence to `Scope`](https://github.com/rust-lang/cargo/pull/17822)
* [enable rustc's terminal-url on nightly](https://github.com/rust-lang/cargo/pull/17772)
* [stop uplifting rlibs](https://github.com/rust-lang/cargo/pull/17715)

#### Rustdoc
* [fix `impl MyTrait for !` syntax highlighting](https://github.com/rust-lang/rust/pull/166538)
* [use source snippet to render `include_*` literals](https://github.com/rust-lang/rust/pull/166414)

#### Clippy
* [`needless_bool`: don't lint when there is a cfg attribute](https://github.com/rust-lang/rust-clippy/pull/18147)
* [`non_zero_suggestions`: don't lint non-`From::from` calls](https://github.com/rust-lang/rust-clippy/pull/18144)
* [fix `inline_trait_bounds` giving a faulty suggestion](https://github.com/rust-lang/rust-clippy/pull/18133)
* [move all lint module declarations to be before use and other module declarations](https://github.com/rust-lang/rust-clippy/pull/18134)

#### Rust-Analyzer
* [don't force-capture locals of `ref` async closure params](https://github.com/rust-lang/rust-analyzer/pull/23739)
* [handle integer width and signedness correctly in consteval intrinsics](https://github.com/rust-lang/rust-analyzer/pull/23680)
* [handle non-UTF-8 files consistently](https://github.com/rust-lang/rust-analyzer/pull/23716)
* [normalize line endings during `VFS::set_file_contents`](https://github.com/rust-lang/rust-analyzer/pull/23332)
* [hir-expand: improve missing proc-macro expander errors](https://github.com/rust-lang/rust-analyzer/pull/23726)

### Rust Compiler Performance Triage

This week, we go back to benchmarking `full` debug-info rather than `line-tables-only` to restore benchmark coverage,
causing a massive regression that reverts the identical improvement from last week.

Other than this it is a relatively quiet week, with some great improvements landing and no significant regressions.
Some of the improvements were by removing two no longer useful caches, sharing debuginfo for inlined functions,
and new early returns in the next trait solver.

Triage done by **@JonathanBrouwer**.
Revision range: [5debe6a1..b2238fc4](https://perf.rust-lang.org/?start=5debe6a1244452beced762385f88a51857a915fc&end=b2238fc4e6a5d91a6199868df5c3b75694832bd6&absolute=false&stat=instructions%3Au)

**Summary**:

| (instructions:u)                   | mean  | range           | count |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regressions ❌ <br /> (primary)    | 11.6% | [0.2%, 59.7%]   | 59    |
| Regressions ❌ <br /> (secondary)  | 9.9%  | [0.2%, 30.6%]   | 47    |
| Improvements ✅ <br /> (primary)   | -0.7% | [-3.3%, -0.1%]  | 135   |
| Improvements ✅ <br /> (secondary) | -1.9% | [-76.8%, -0.1%] | 168   |
| All ❌✅ (primary)                 | 3.0%  | [-3.3%, 59.7%]  | 194   |


1 Regression, 13 Improvements, 14 Mixed; 5 of them in rollups
210 artifact comparisons made in total

[Full report here](https://github.com/rust-lang/rustc-perf/blob/8324e06b6df77580833c61fb05caf849c42ada83/triage/2026/2026-11-30.md)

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

Rusty Events between 2026-12-02 - 2026-12-30 🦀

### Virtual
* 2026-11-26 | Virtual | [betterCode() Rust](https://rust.bettercode.eu/)
    * [**betterCode() Rust 2026**](https://rust.bettercode.eu/)
* 2026-11-28 | Virtual (Charlottesville, VA, US) | [Charlottesville Rust Meetup](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Getting Started with Game Development in Rust and Bevy**](https://www.meetup.com/charlottesville-rust-meetup/events/317399210/)
* 2026-12-01 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Cursed Rust**](https://luma.com/omlooqv8)
* 2026-12-01 | Virtual | [ERNI](https://www.eventbrite.es/o/erni-30130841744)
    * [**Memory-safe by design: How Rust strengthens security in medtech**](https://www.eventbrite.es/e/memory-safe-by-design-how-rust-strengthens-security-in-medtech-tickets-2003651953931)
* 2026-12-01 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Christmas Coding Challenge - Kick Off!**](https://www.meetup.com/women-in-rust/events/316993134/)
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
* 2026-12-08 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**👋 Community Catch Up**](https://www.meetup.com/women-in-rust/events/316993086/)
* 2026-12-12 | Virtual (Charlottesville, VA, US) | [Charlottesville Rust Meetup](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Building a Game with Rust and Bevy: Putting It All Together**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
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

### Asia
* 2026-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**December 2026 Rustacean Meetup**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12 | Shah Alam, MY | [Rust Malaysia Meetup](https://discord.gg/Uz88bnZA3B)
    * [**Year End Hack (Rust Meetup December 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europe
* 2026-11-25 | Amsterdam, NL | [Rust Developers Amsterdam Group](https://www.meetup.com/rust-amsterdam-group)
    * [**Rust Meetup @ Reclamefolder**](https://www.meetup.com/rust-amsterdam-group/events/317381204/)
* 2026-11-25 | Dortmund, DE | [Rust Dortmund](https://www.meetup.com/rust-dortmund)
    * [**On-site Rust Ratatui Workshop in Dortmund**](https://www.meetup.com/rust-dortmund/events/317393392/)
* 2026-11-26 | Berlin, DE | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Berlin Talks: The next generation**](https://www.meetup.com/rust-berlin/events/317497055/)
* 2026-11-26 | Berlin, DE | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Berlin on location 🏳️‍🌈 – Edition 020**](https://www.meetup.com/rust-berlin/events/317543387/)
* 2026-11-26 | Copenhagen, DK | [Copenhagen Rust Community](https://www.meetup.com/copenhagen-rust-community)
    * [**Rust meetup #73 sponsored by Adapt!**](https://www.meetup.com/copenhagen-rust-community/events/317181792/)
* 2026-11-26 | London, UK | [Rust London User Group](https://www.meetup.com/rust-london-user-group)
    * [**Rust London x Zed**](https://www.meetup.com/rust-london-user-group/events/317253958/)
* 2026-11-26 | Manchester, UK | [Rust Manchester](https://www.meetup.com/rust-manchester)
    * [**Rust Manchester November Code Night**](https://www.meetup.com/rust-manchester/events/317222338/)
* 2026-11-26 | Stockholm, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Rust Meetup @Lovable**](https://www.meetup.com/stockholm-rust/events/317161063/)
* 2026-11-28 | Stockholm, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Ferris' Fika Forum #32**](https://www.meetup.com/stockholm-rust/events/317458938/)
* 2026-11-30 | Augsburg, DE | [Rust Meetup Augsburg](https://rust-augsburg.github.io/meetup)
    * [**Rust Meetup #22**: Mert Yildiz: Sleepless in Tokio - Channel your inner actor with Rust](https://rust-augsburg.github.io/meetup/Meetup_22.html)
* 2026-12-01 | Milano, MI, IT | [Rust Language Milan](https://www.meetup.com/rust-language-milano/events/)
    * [**Web Applications in Rust with Dioxus & Axum**](https://www.meetup.com/rust-language-milan/events/317485676/)
* 2026-12-01 | Paris, FR | [Rust Paris](https://www.meetup.com/rust-paris)
    * [**Rust meetup #90**](https://www.meetup.com/rust-paris/events/316865676/)
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**From Curiosity to Capability: Build Your Own Device Swarm**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-02 | Köln, DE | [Rust Cologne](https://www.meetup.com/rust-cologne-bonn/events/)
    * [**Rust in December: Streaming Glühwein**](https://www.meetup.com/rustcologne/events/317564826/)
* 2026-12-04 | Hybrid (Moscow, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-08 | Dresden, DE | [Rust Dresden](https://github.com/rust-dresden)
    * [**Meetup 4**](https://pretix.eu/rust-dresden/on-location-4/)
* 2026-12-08 | München, DE | [Rust Munich](https://www.meetup.com/rust-munich/events/)
    * [**Rust Munich 2026 / 4 - Hacking Evening**](https://www.meetup.com/rust-munich/events/317565563/)
* 2026-12-10 | Copenhagen, DK | [Copenhagen Rust Community](https://www.meetup.com/copenhagen-rust-community/events/)
    * [**Rust Hack Night #13: Advent of Code, sponsored by PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2025-11-13 | Geneva, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2026-12-22 | Leipzig, SN, DE | [Rust - Modern Systems Programming in Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/)
    * [**Topic TBD**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### North America
* 2026-11-28 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**South Station Rust Lunch, Nov 28**](https://www.meetup.com/bostonrust/events/316924412/)
* 2026-12-03 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**December Monthly Social**](https://www.meetup.com/rust-montreal/events/317415310/)
* 2026-12-04 | New York, NY, US | [Rust NYC](https://www.meetup.com/rust-nyc)
    * [**Rust NYC: The UnConf 2026.**](https://www.meetup.com/rust-nyc/events/317259308/)
* 2026-12-04 | New York, NY, US | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**👋Women in Rust x Rust NYC UnConf 2026**](https://www.meetup.com/women-in-rust/events/317383331/)
* 2026-12-15 | San Francisco, CA, US | [San Francisco Rust Study Group](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking in Person**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)

If you are running a Rust event please add it to the [calendar] to get
it mentioned here. Please remember to add a link to the event too.
Email the [Rust Community Team][community] for access.

[calendar]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[community]: mailto:community-team@rust-lang.org

## Jobs

Please see the latest [Who's Hiring thread on r/rust](INSERT_LINK_HERE)

# Quote of the Week

> > I read somewhere that even JK Rowling is planning to rewrite the Harry Potter books in Rust.
>
> doubt she'd ever get the time-turner scenes past the borrow checker without wrapping the whole third book in unsafe blocks

– [/r/Miguel_Liste answering /u/ksceriath on r/rust](https://www.reddit.com/r/rust/comments/1y77rwn/serious_question/19tamm4eudfr5/)

Thanks to [Maciej Dziardziel](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1852) for the suggestion!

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

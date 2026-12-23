Title: This Week in Rust 683
Number: 683
Date: 2026-12-23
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

This week's crate is [rust-actor-framework](https://crates.io/crates/rust-actor-framework), a statically typed actor framework.

Thanks to [Phil Skillwon](https://users.rust-lang.org/t/crate-of-the-week/2704/1750) for the self-suggestion!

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

614 pull requests were [merged in the last week][merged]

[merged]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-15..2026-12-22

#### Compiler
* [add unstable flag for emitting debuginfo for constant integer items up to 64 bits⁠](https://github.com/rust-lang/rust/pull/166501)
* [fix known alias liveness issues](https://github.com/rust-lang/rust/pull/161154)
* [fix where clause parsing of type aliases & const items](https://github.com/rust-lang/rust/pull/165256)
* [`include_str!` optimizations](https://github.com/rust-lang/rust/pull/167666)
* [`offload`: add `LibOffload` option for Offload Flag](https://github.com/rust-lang/rust/pull/167676)
* [pass c variadic complex float](https://github.com/rust-lang/rust/pull/167231)
* [suggest Rust format for Python `!r` and `!s` conversions](https://github.com/rust-lang/rust/pull/167578)
* [suggest `Self` instead of `self` in the type of an unnamed parameter](https://github.com/rust-lang/rust/pull/167331)
* [suggest local type annotations from return and block contexts](https://github.com/rust-lang/rust/pull/167678)
* [suggest swapping `==` operands when unsuffixed literals are involved](https://github.com/rust-lang/rust/pull/166178)
* [support boolean expressions in `is_*_feature_detected!`](https://github.com/rust-lang/rust/pull/165619)
* [`typeck`: store `node_types` in an `IndexVec` instead of a `HashMap`](https://github.com/rust-lang/rust/pull/167029)
* [view-types: add a `view_projection!()` macro](https://github.com/rust-lang/rust/pull/166587)
* [view-types: rework field checking](https://github.com/rust-lang/rust/pull/167203)
* [view-types: teach the borrow checker about view types](https://github.com/rust-lang/rust/pull/167447)

#### Library
* [add associated function `Box::into_inner_with_allocator`](https://github.com/rust-lang/rust/pull/166271)
* [add `write_bytes_volatile`](https://github.com/rust-lang/rust/pull/167612)
* [`BinaryHeap`: make `clone_from` match `clone`, drop `AllocatorNightly` bound …](https://github.com/rust-lang/rust/pull/167617)
* [BPF: allow all libcalls](https://github.com/rust-lang/rust/pull/165353)
* [complex numbers: add c-variadic support on x86 and `x86_64`](https://github.com/rust-lang/rust/pull/167706)
* [f16b constants](https://github.com/rust-lang/rust/pull/167395)
* [fix forgotten allocator in `BTreeMap::clone`](https://github.com/rust-lang/rust/pull/167850)
* [fix inconsistent range bound validation in BTreeMap and BTreeSet](https://github.com/rust-lang/rust/pull/167667)
* [fix integer overflow in `StableHash`](https://github.com/rust-lang/rust/pull/167856)
* [fix `Split{,Mut}::size_hint` overflow on ZST slices of length `usize::MAX`](https://github.com/rust-lang/rust/pull/167303)
* [reflection: add `TypeId::align`](https://github.com/rust-lang/rust/pull/167904)
* [reflection: add `fn_def_to_code` method on TypeId](https://github.com/rust-lang/rust/pull/167381)
* [stabilize `once_cell_get_mut`](https://github.com/rust-lang/rust/pull/167851)

#### Cargo
* [`build-analysis`: tolerate unknown log events and dirty reasons](https://github.com/rust-lang/cargo/pull/17941)
* [`config` add the alias table to the schema](https://github.com/rust-lang/cargo/pull/17951)
* [`config`: add `struct` for install table](https://github.com/rust-lang/cargo/pull/17960)
* [`config`: don't merge alias between layers](https://github.com/rust-lang/cargo/pull/17844)
* [`config`: fix a schema bug for progress](https://github.com/rust-lang/cargo/pull/17955)
* [don't delete .dwo files when clearing the `out_dir`](https://github.com/rust-lang/cargo/pull/17950)
* [`lints`: fix `unused_deps` false positives and negatives](https://github.com/rust-lang/cargo/pull/17897)
* [`install`: `install.root` is now always config relative](https://github.com/rust-lang/cargo/pull/17784)
* [`install`: treat `CARGO_INSTALL_ROOT` like other config env](https://github.com/rust-lang/cargo/pull/17952)
* [resolver: keep locked but too-new versions](https://github.com/rust-lang/cargo/pull/17850)
* [don't make files world writeable](https://github.com/rust-lang/cargo/pull/17949)

#### Rustdoc
* [fix private reexport display](https://github.com/rust-lang/rust/pull/167623)
* [hide where clauses `T: [const Destruct]`](https://github.com/rust-lang/rust/pull/167123)
* [simplify tabs handling in "settings" popover](https://github.com/rust-lang/rust/pull/165714)

#### Clippy
* [`cast_ptr_alignment`: suggest using `try_cast_aligned`](https://github.com/rust-lang/rust-clippy/pull/17864)
* [demote `new_instead_of_clear` to nursery](https://github.com/rust-lang/rust-clippy/pull/18257)
* [fix `iter_on_empty_collections` suggestion for `None` with specified type](https://github.com/rust-lang/rust-clippy/pull/18121)
* [make `question_mark` to remove redundant block when outer scope will not be polluted](https://github.com/rust-lang/rust-clippy/pull/16936)
* [preserve caller locations in closure rewrites](https://github.com/rust-lang/rust-clippy/pull/17720)

#### Rust-Analyzer
* [`diagnostics`: split `TraitImplIncorrectSafety` into distinct rustc errors](https://github.com/rust-lang/rust-analyzer/pull/22463)
* [fallback refactorings](https://github.com/rust-lang/rust-analyzer/pull/23834)
* [add `Clone` to some iterators over `la_arena::ArenaMap`](https://github.com/rust-lang/rust-analyzer/pull/23851)
* [fix incorrect spans for operators in SCIP](https://github.com/rust-lang/rust-analyzer/pull/23859)
* [reorder complete detail const value after import](https://github.com/rust-lang/rust-analyzer/pull/23870)
* [support hover literal in macro](https://github.com/rust-lang/rust-analyzer/pull/23876)
* [use correct errors in `LowererCtx::parent_arg`](https://github.com/rust-lang/rust-analyzer/pull/23865)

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

Rusty Events between 2026-12-23 - 2027-01-20 🦀

### Virtual
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-17 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328457/)
* 2026-12-20 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Third Sunday**](https://www.meetup.com/dallasrust/events/316563036/)
* 2026-12-22 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Fourth Tuesday Rust Bookclub**](https://www.meetup.com/dallasrust/events/310254766/)
* 2026-12-28 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Monthly Town Hall**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)
* 2026-12-31 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328460/)
* 2026-12-31 | Virtual (Göteborg, SE) | [Rust Göteborg](https://www.meetup.com/rustgbg)
    * [**We Are Moving to Göteborg Socials and Afterwork Club! New chapter for us🎉❤️**](https://www.meetup.com/rustgbg/events/317268585/)
* 2027-01-03 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331279/)
* 2027-01-04 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Cursed Rust - Milan Šedivý**](https://luma.com/omlooqv8)
* 2027-01-05 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**ComChan: A Blazingly Fast serial monitor with a plotter TUI written in Rust - Vaishnav Sabari Girish**](https://luma.com/hzqn09bv)
* 2027-01-05 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Rust Conferences CfP session**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-06 | Virtual (Indianapolis, IN, US) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - with Social Distancing**](https://www.meetup.com/indyrs/events/317792309/)

### Europe
* 2026-12-17 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust & AI: Show and Tell**](https://www.meetup.com/bergen-rust-new-technology/events/317552826/)
* 2026-12-19 | Stockholm, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Ferris' Fika Forum #33**](https://www.meetup.com/stockholm-rust/events/317751018/)
* 2026-12-22 | Leipzig, DE | [Rust - Modern Systems Programming in Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig)
    * [**Topic TBD**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### North America
* 2026-12-16 | Chicago, IL, US | [Chicago Rust Meetup](https://www.meetup.com/chicago-rust-meetup)
    * [**Rust Happy Hour**](https://www.meetup.com/chicago-rust-meetup/events/317792757/)
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-19 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Lechmere Rust Lunch, Dec 19**](https://www.meetup.com/bostonrust/events/317664732/)
* 2027-01-02 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, Jan 2**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Saint Louis, MO, US | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Rust iterators and streams**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, Jan 9**](https://www.meetup.com/bostonrust/events/317664743/)

If you are running a Rust event please add it to the [calendar] to get
it mentioned here. Please remember to add a link to the event too.
Email the [Rust Community Team][community] for access.

[calendar]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[community]: mailto:community-team@rust-lang.org

## Jobs

Please see the latest [Who's Hiring thread on r/rust](INSERT_LINK_HERE)

# Quote of the Week

> We should think outside the box for ways to radically improve iteration time and enable distributed builds.

– [Nicholas Matsakis on his blog](https://smallcultfollowing.com/babysteps/blog/2026/12/21/reflecting-on-2026/?utm_source=atom_feed)

Look, I get it, you're all completely busy with christmas preparations, but please help this editor out next week, will ya?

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
* [alex-semenyuk](https://github.com/alex-semenyuk)

*Email list hosting is sponsored by [The Rust Foundation](https://foundation.rust-lang.org/)*

<small>[Discuss on r/rust](REDDIT_LINK_HERE)</small>

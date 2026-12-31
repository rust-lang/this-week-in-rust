Title: This Week in Rust 684
Number: 684
Date: 2026-12-30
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
* [Announcing Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/)

### Foundation
* [Rust Foundation Board Updates](https://rustfoundation.org/media/rust-foundation-board-updates-december-2026/)

### Newsletters

### Project/Tooling Updates

<!-- IMPORTANT NOTE: We are no longer accepting pull request submissions for the Project/Tooling Updates section.
See here for details: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observations/Thoughts
* [Securing Rust's supply chain with Trusted Publishing (and the mistakes to avoid)](https://kerkour.com/trusted-publishing)
* [Rust in 2027: Runtime safety as the new normal](https://smallcultfollowing.com/babysteps/blog/2026/12/24/runtime-safety/)
* [Put the design where the proof can see it](https://debasishg.github.io/blog/proof-centralize/)
* [Inside a Provably Safe GPU Kernel: From Spec to Proof](https://nihalpasham.github.io/posts/inside-a-provably-safe-gpu-kernel/)
* [The admin panel is dead. Long live the admin panel!](https://tevkert.dev/blog/the-admin-panel-is-dead)

### Rust Walkthroughs
* [Bevy for Broadcast](https://spencer.imbleau.com/blog/bevy-for-broadcast/)
* [OS sandboxing and black-box evals in a native Rust coding agent](https://ftooling.dev/blog/os-sandboxing-and-black-box-evals)
* [RFID sensor with ESP32 and Rust](https://dariushmoshiri.com/posts/esp-rfid-rust/)
* [Learn Procedural Macros by Reinventing `thiserror`](https://suddle.dev/posts/proc-macros/)
* [Building Rsht: A Native Cross-Platform YouTube, Shorts & Music Desktop Client in Rust, egui, and libmpv](https://dev.to/manish0467/building-rsht-a-native-cross-platform-youtube-shorts-music-desktop-client-in-rust-egui-and-11do)

* [After rayon: Single-Threaded Speedups at 100K Stars](https://vilgelm.com/blog/34-after-rayon-getting-the-next-4-300-speedups-at-100k-stars-with/)

### Research
* [Zero-Allocation Compiler-Level Reverse-Mode Autodiff for Real-Time Robotics in Rust (std::autodiff / LLVM Enzyme audit & rt-autodiff)](https://doi.org/10.5281/zenodo.25525336)

### Miscellaneous

## Crate of the Week

This week's crate is [du-t3](https://crates.io/crates/du-t3), a dependent type theory eDSL that runs directly inside Rust.

Thanks to [Lev Zlotnik](https://users.rust-lang.org/t/crate-of-the-week/2704/1754) for the self-suggestion!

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

430 pull requests were [merged in the last week][merged]

[merged]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-22..2026-12-29

#### Compiler
* [cleanup pre-lto bitcode once LTO is done](https://github.com/rust-lang/rust/pull/167639)
* [do temporary lifetime extension in a single pass](https://github.com/rust-lang/rust/pull/165229)
* [don't inline large closures anymore](https://github.com/rust-lang/rust/pull/167038)
* [give each thread it's own `canonicalizer_states,` to reduce the contention](https://github.com/rust-lang/rust/pull/168010)
* [lint transmutes into uninhabited types in `invalid_value`](https://github.com/rust-lang/rust/pull/168120)
* [perf: collect `potentially_region_dependent_goals` lazily when we actually need them](https://github.com/rust-lang/rust/pull/167990)
* [place the drop glue of coroutines next to the coroutine itself](https://github.com/rust-lang/rust/pull/167776)
* [pre-allocate def ids for fresh lifetimes during resolution](https://github.com/rust-lang/rust/pull/167989)
* [reject default items in inherent impls](https://github.com/rust-lang/rust/pull/167512)

#### Library
* [add `Vec::try_from_fn`](https://github.com/rust-lang/rust/pull/167977)
* [fix unsoundness in `BTreeMap` mutable iteration `Debug` impls](https://github.com/rust-lang/rust/pull/167158)
* [fmt: implement `Debug` for `Formatter`](https://github.com/rust-lang/rust/pull/166245)

#### Cargo
* [avoid acquiring the shell mutex in the resolver hot path](https://github.com/rust-lang/cargo/pull/17996)
* [config: split `Scope::Path` into `User` and `Local`](https://github.com/rust-lang/cargo/pull/17919)
* [stabilize `-Cembed-metadata=no` as rlib default behavior](https://github.com/rust-lang/cargo/pull/17533)
* [stop passing a dead host `-L` with `--target`](https://github.com/rust-lang/cargo/pull/17954)
* [gc: track and clean whole workspace output directories](https://github.com/rust-lang/cargo/pull/17524)
* [git cli vcs detection](https://github.com/rust-lang/cargo/pull/17971)

#### Rustdoc
* [fix panic on multi-byte whitespace in `unescaped_backticks` lint](https://github.com/rust-lang/rust/pull/168092)
* [preserve full URL in `bare_urls` bracket suggestion](https://github.com/rust-lang/rust/pull/168138)

#### Clippy
* [add new lint: `matches_with_unrelated_if`](https://github.com/rust-lang/rust-clippy/pull/17910)
* [fix `len_without_is_empty` ICE in const trait item](https://github.com/rust-lang/rust-clippy/pull/18292)
* [fix `redundant_closure_call` false positives in the `gen` closures](https://github.com/rust-lang/rust-clippy/pull/18276)
* [fix release instruction for clippy-utils](https://github.com/rust-lang/rust-clippy/pull/18288)
* [fix: suggest `!=` for types with total ordering](https://github.com/rust-lang/rust-clippy/pull/18235)
* [`mem_replace_with_default`: don't lint in const contexts](https://github.com/rust-lang/rust-clippy/pull/18261)
* [`needless_bitwise_bool`: suggest a smaller diff](https://github.com/rust-lang/rust-clippy/pull/16714)

#### Rust-Analyzer
* [`StaticIndex::add_file`: use the entry API to lookup-or-insert in `def_map`](https://github.com/rust-lang/rust-analyzer/pull/23924)
* [don't panic on normalization failure for `drop_glue()`](https://github.com/rust-lang/rust-analyzer/pull/23879)
* [expand `$(...)?` in macro output for every matched value](https://github.com/rust-lang/rust-analyzer/pull/23899)
* [expand macro and go to definition on a derive inside `cfg_attr`](https://github.com/rust-lang/rust-analyzer/pull/23897)
* [sync `obligations_for_self_ty()`](https://github.com/rust-lang/rust-analyzer/pull/23912)
* [use `attach_db_allow_change` in `analysis-stats --parallel`](https://github.com/rust-lang/rust-analyzer/pull/23903)
* [harmonize conditions in `FindUsages::{found_name,found_name_ref}`](https://github.com/rust-lang/rust-analyzer/pull/23925)

### Rust Compiler Performance Triage


Quiet week because of holidays, but overall positive, coming mostly from not marking large closures as inline anymore.
Another big win for incremental came from changing how we place drop glue for coroutines in codegen units.

Triage done by **@panstremek**.
Revision range: [361f5fbf..78d83d0e](https://perf.rust-lang.org/?start=361f5fbf3dfb9e552d9871f22b6633d0bdbcde50&end=78d83d0e10c4c51ac7ece97f9594c9570d2f5113&absolute=false&stat=instructions%3Au)

**Summary**:

| (instructions:u)                   | mean   | range           | count |
|:----------------------------------:|:------:|:---------------:|:-----:|
| Regressions ❌ <br /> (primary)    | 1.2%   | [0.2%, 2.5%]    | 3     |
| Regressions ❌ <br /> (secondary)  | 1.2%   | [0.1%, 2.6%]    | 3     |
| Improvements ✅ <br /> (primary)   | -15.8% | [-55.9%, -0.2%] | 12    |
| Improvements ✅ <br /> (secondary) | -0.7%  | [-1.3%, -0.2%]  | 14    |
| All ❌✅ (primary)                 | -12.4% | [-55.9%, 2.5%]  | 15    |


1 Regression, 2 Improvements, 2 Mixed; 0 of them in rollups
132 artifact comparisons made in total

[Full report here](https://github.com/panstromek/rustc-perf/blob/ed8194b9850f55c89ce52dfe459b2041eb37f623/triage/2026/2026-12-28.md)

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

Rusty Events between 2026-12-30 - 2027-01-27 🦀

### Virtual
* 2026-12-21 - 2027-01-02 | Virtual | [virtax](https://github.com/boxd-sh/virtax)
    * [**virtax Holiday Hackathon**](https://virtax.dev/hackathon/)
* 2026-12-31 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328460/)
* 2026-12-31 | Virtual (Göteborg, SE) | [Rust Göteborg](https://www.meetup.com/rustgbg)
    * [**We Are Moving to Göteborg Socials and Afterwork Club! New chapter for us🎉❤️**](https://www.meetup.com/rustgbg/events/317268585/)
* 2027-01-03 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331279/)
* 2027-01-04 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Cursed Rust - Milan Šedivý**](https://luma.com/omlooqv8)
* 2027-01-04 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪](https://www.meetup.com/code-mavens)
    * [**Online: Cursed Rust - Milan Šedivý**](https://www.meetup.com/code-mavens/events/317894146/)
* 2027-01-05 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**ComChan: A Blazingly Fast serial monitor with a plotter TUI written in Rust - Vaishnav Sabari Girish**](https://luma.com/hzqn09bv)
* 2027-01-05 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Rust Conferences CfP session**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-05 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪](https://www.meetup.com/code-mavens)
    * [**ComChan: A Blazingly Fast serial monitor with a plotter TUI written in Rust**](https://www.meetup.com/code-mavens/events/317894159/)
* 2027-01-06 | Virtual (Indianapolis, IN, US) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - with Social Distancing**](https://www.meetup.com/indyrs/events/317792309/)
* 2027-01-14 | Virtual (Berlin, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317822136/)
* 2027-01-17 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Third Sunday**](https://www.meetup.com/dallasrust/events/316563689/)
* 2027-01-19 | Virtual (Washington, DC, US) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Mid-month Rustful**](https://www.meetup.com/rustdc/events/317792196/)
* 2027-01-20 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Where Did the Bad Row Go?**](https://www.meetup.com/vancouver-rust/events/316292872/)
* 2027-01-21 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Writing Cryptographic Applications in Rust**](https://luma.com/eg2a9p5s)
* 2027-01-21 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪](https://www.meetup.com/code-mavens)
    * [**Writing Cryptographic Applications in Rust - by Shachar Langbeheim**](https://www.meetup.com/code-mavens/events/317894361/)
* 2027-01-25 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Monthly Town Hall**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)
* 2027-01-26 | Virtual (Dallas, TX, US) | [Dallas Rust User Meetup](https://www.meetup.com/dallasrust)
    * [**Fourth Tuesday Rust Bookclub**](https://www.meetup.com/dallasrust/events/317041534/)

### Europe
* 2027-01-12 | Luzern, CH | [Rust Talks Luzern](https://rust-luzern.ch/)
    * [**Rust Talks Luzern at ERNI**](https://rust-luzern.ch/)
* 2027-01-14 | Geneva, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2027-01-19 | Zürich, CH | [Rust Zürisee](https://www.meetup.com/rust-zurich)
    * [**Rust and Robotics**](https://www.meetup.com/rust-zurich/events/317759155/)
* 2027-01-21 | Milano, IT | [Rust Language Milan](https://www.meetup.com/rust-language-milano)
    * [**From Curiosity to Capability: Build Your Own Device Swarm**](https://www.meetup.com/rust-language-milan/events/317746345/)
* 2027-01-21 | Utrecht, NL | [RustNL](https://www.meetup.com/rust-amsterdam)
    * [**Rust Embedded in Utrecht**](https://www.meetup.com/rust-nederland/events/316211220/)

### North America
* 2027-01-02 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, Jan 2**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**January Monthly Social**](https://www.meetup.com/rust-montreal/events/317840011/)
* 2027-01-07 | Saint Louis, MO, US | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Rust iterators and streams**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, Jan 9**](https://www.meetup.com/bostonrust/events/317664743/)
* 2027-01-14 | Lehi, UT, US | [Utah Rust](https://www.meetup.com/utah-rust)
    * [**Jan Rust Meetup**](https://www.meetup.com/utah-rust/events/318008144/)
* 2027-01-16 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Somerville Union Square Rust Lunch, Jan 16**](https://www.meetup.com/bostonrust/events/317664747/)
* 2027-01-19 | San Francisco, CA, US | [San Francisco Rust Study Group](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking in Person**](https://www.meetup.com/san-francisco-rust-study-group/events/317783097/)
* 2027-01-20 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Where Did the Bad Row Go?**](https://www.meetup.com/vancouver-rust/events/316292872/)
* 2027-01-21 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Evening Boston Rust Meetup, Jan 21**](https://www.meetup.com/bostonrust/events/317877189/)
* 2027-01-23 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Boston Common Rust Lunch, Jan 23**](https://www.meetup.com/bostonrust/events/317664750/)

If you are running a Rust event please add it to the [calendar] to get
it mentioned here. Please remember to add a link to the event too.
Email the [Rust Community Team][community] for access.

[calendar]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[community]: mailto:community-team@rust-lang.org

## Jobs

Please see the latest [Who's Hiring thread on r/rust](INSERT_LINK_HERE)

# Quote of the Week

> Again, not a single Rustacean
> provided a quote nomination
> And in my state of desperation
> Have here ye my rhymed lamentation.

– llogiq, exactly here

[Please submit quotes and vote for next week!](https://users.rust-lang.org/t/twir-quote-of-the-week/328)

This Week in Rust is edited by:

* [nellshamrell](https://github.com/nellshamrell)
* [llogiq](https://github.com/llogiq)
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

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
* [Rust, Post-Quantum Cryptography, and You](https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/)
* [End of Year Rewind: RustConf 2026](https://rustfoundation.org/media/end-of-year-rewind-rustconf-2026/)

### Newsletters
* [The Embedded Rustacean Issue #86](https://www.theembeddedrustacean.com/p/the-embedded-rustacean-issue-86)
* [This Month in Rust OSDev: November 2026 | Rust OSDev](https://rust-osdev.com/this-month/2026-11/)

### Project/Tooling Updates

<!-- IMPORTANT NOTE: We are no longer accepting pull request submissions for the Project/Tooling Updates section.
See here for details: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observations/Thoughts
* [Finding logic bugs without general-purpose bug oracles](https://www.anthropic.com/research/finding-logic-bugs)
* [A Month Of Rust](https://tylerhillery.com/blog/a-month-of-rust/)
* [100+ Rust Statistics for 2027: Adoption, Jobs, and Trends](https://serokell.io/blog/100-rust-statistics-for-2027-adoption-jobs-and-trends)
* [If you use Tokio, you should override the default allocator](https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/)
* [We Started Moving Our Busiest Endpoints to Laravel Rust](https://talivio.com/blog/we-started-moving-hot-paths-to-laravel-rust)
* [Rewriting Shopify’s Storefront Renderer in Rust (2026) - Shopify](https://shopify.engineering/rust)
* [Making rustc faster with TPDE](https://technop.org/blog/tpde/)
* [video] [What's next for Rust's type system - lcnr | EuroRust 2026](https://www.youtube.com/watch?v=KwaHjopoDzo)
* [video] [Lessons from building a background task processing library](https://www.youtube.com/watch?v=4y9G15hIFTw)
* [video] [Inside Cloud Hypervisor: From KVM to a Running VM](https://www.youtube.com/watch?v=LykYE2HaRnI)
### Rust Walkthroughs
* [Handling Business Errors in Rust](https://blog.dolczyk.rocks/blogs/handling-business-errors-in-rust/)
* [Writing unsafe Rust](https://andygauge.github.io/2026/12/07/writing-unsafe-rust.html)
* [Embedded Rust from Scratch](https://rodrigodd.github.io/2026/12/05/rust-embedded-from-scratch.html)

* [Rust in production: from embedded systems to the cloud](https://kerkour.com/rust-in-production-2026)
* [A Year of Apache DataSketches in Rust](https://www.tisonkun.io/posts/datasketches-rust/)
* [Fork Off: fixing an old Tarpaulin bug](https://xd009642.github.io/2026/12/07/fork-off-fixing-an-old-tarpaulin-bug/)

### Rust Walkthroughs

* [Opt-in at the type level](https://heikoseeberger.de/2026-12-08-opt-in-at-the-type-level/)
* [Don't chop your bits off with Rust](https://bitfieldconsulting.com/posts/chop-bits-off)
* [Handling Business Errors in Rust](https://blog.dolczyk.rocks/blogs/handling-business-errors-in-rust/)
* [Why are you making me use traits?](https://hemomorphic.alexblood.net/posts/why-are-you-making-me-use-traits/)
* [Reading the MacBook accelerometer from Rust, without root or a permission prompt](https://dev.to/nothink_5df5c6106cd93acbd/reading-the-macbook-accelerometer-from-rust-without-root-or-a-permission-prompt-cce)
* [video] [series] [Build a Wallet API in Rust — Part 9: Safe Money Transfers with Transactions](https://www.youtube.com/watch?v=_rgANGT5mQI)

### Research

### Miscellaneous

* [Interactive Rust Quiz Trainer: 120+ Questions with Explanations](https://eagle2000.space/en/rust-quiz/)

## Crate of the Week

<!-- COTW goes here -->

[Please submit your suggestions and votes for next week][submit_crate]!

[submit_crate]: https://users.rust-lang.org/t/crate-of-the-week/2704

## Calls for Testing
An important step for RFC implementation is for people to experiment with the
implementation and give feedback, especially before stabilization.

If you are a feature implementer and would like your RFC to appear in this list, add a
`call-for-testing` label to your RFC along with a comment providing testing instructions and/or
guidance on which aspect(s) of the feature need testing.

*No calls for testing were issued this week by
[Rust](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen),
[Cargo](https://github.com/rust-lang/cargo/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen),
[Rustup](https://github.com/rust-lang/rustup/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen) or
[Rust language RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing%20state%3Aopen).*

[Let us know](https://github.com/rust-lang/this-week-in-rust/issues) if you would like your feature to be tracked as a part of this list.

## Call for Participation - Events

Are you a new or experienced speaker looking for a place to share something cool? This section highlights events that are being planned and are accepting submissions to join their event as a speaker.

<!-- CFPs go here, use this format: * [**event name**](URL to CFP)| Date CFP closes in YYYY-MM-DD | city,state,country | Date of event in YYYY-MM-DD -->
<!-- or if none - *No Calls for papers or presentations were submitted this week.* -->

If you are an event organizer hoping to expand the reach of your event, please submit a link to the website through a [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) or by reaching out on [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) or [Mastodon](https://mastodon.social/@thisweekinrust)!

## Updates from the Rust Project

<!-- Rust updates go here -->

### Rust Compiler Performance Triage

This week we changed our benchmarks to default to the next trait solver, which recently started its
final road to stabilization. This hid a few actual improvements, the largest one coming from
[#166972](https://github.com/rust-lang/rust/pull/166972).

Note that the performance of the next trait solver, which is heading towards stabilization, is worse
than the performance of the old solver in some cases, and better in others. In the recent months, a lot
of performance work has landed that has improved the performance of *both* solvers, which partially
skews the results. We expect that once the next solver is stabilized, it will unblock us to improve its performance
further, also by removing the implementation of the old trait solver.

Triage done by **@kobzol**.
Revision range: [b2238fc4..1a70eb84](https://perf.rust-lang.org/?start=b2238fc4e6a5d91a6199868df5c3b75694832bd6&end=1a70eb840fb8121ed6a80998b2c2d229a4db001a&absolute=false&stat=instructions%3Au)

**Summary**:

| (instructions:u)                   | mean   | range            | count |
|:----------------------------------:|:------:|:----------------:|:-----:|
| Regressions ❌ <br /> (primary)    | 9.5%   | [0.2%, 118.7%]   | 290   |
| Regressions ❌ <br /> (secondary)  | 6.7%   | [0.2%, 77.8%]    | 283   |
| Improvements ✅ <br /> (primary)   | -3.9%  | [-13.8%, -0.3%]  | 25    |
| Improvements ✅ <br /> (secondary) | -12.8% | [-80.6%, -0.1%]  | 47    |
| All ❌✅ (primary)                 | 8.4%   | [-13.8%, 118.7%] | 315   |

4 Regressions, 10 Improvements, 18 Mixed; 2 of them in rollups
195 artifact comparisons made in total

[Full report here](https://github.com/rust-lang/rustc-perf/blob/b95c89de4ed2910438685ebf8da9672d8557d937/triage/2026/2026-12-07.md).

### [Approved RFCs](https://github.com/rust-lang/rfcs/commits/master)

Changes to Rust follow the Rust [RFC (request for comments) process](https://github.com/rust-lang/rfcs#rust-rfcs). These
are the RFCs that were approved for implementation this week:

<!-- Use either
* [Item title](Item URL)
  - or
* *No RFCs were approved this week.*
-->

### [Approved RFCs](https://github.com/rust-lang/rfcs/commits/main)

Changes to Rust follow the Rust [RFC (request for comments) process](https://github.com/rust-lang/rfcs#rust-rfcs). These
are the RFCs that were approved for implementation this week:

* [Fix typo in RFC 2094 reborrow constraints](https://github.com/rust-lang/rfcs/pull/4033)

### Final Comment Period

Every week, [the team](https://www.rust-lang.org/team.html) announces the 'final comment period' for RFCs and key PRs
which are reaching a decision. Express your opinions now.

#### Tracking Issues & PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [std: Map `ENOPROTOOPT` and `WSAENOPROTOOPT` to `Unsupported` rather than `Uncategorized`](https://github.com/rust-lang/rust/pull/167295)
* [implement `PartialEq<VecDeque<U>>` for `Vec<T>`, `&[T]`, `&mut [T]`, `[T; N]`, `&[T; N]` and `&mut [T; N]`](https://github.com/rust-lang/rust/pull/163753)
* [Document that SocketAddrV6 flowinfo is OS-dependent](https://github.com/rust-lang/rust/pull/166789)
* [Fix Command::spawn, Command::status, and Command::exec returning InvalidInput error when env with interior nul byte was added and then removed/cleared out](https://github.com/rust-lang/rust/pull/165447)
* [Tracking Issue for `OnceCell/Lock::get_mut_or_init`](https://github.com/rust-lang/rust/issues/121641)
* [Stabilize feature `unix_kill_process_group`](https://github.com/rust-lang/rust/pull/166442)
* [Guarantee that the global allocator never unwinds](https://github.com/rust-lang/rust/pull/164200)
* [fmt: Implement `Debug` for `Formatter`](https://github.com/rust-lang/rust/pull/166245)
* [stabilize `Box::new_uninit_in` and `Box::new_zeroed_in`](https://github.com/rust-lang/rust/pull/166148)
* [std: map Haiku's B_UNSUPPORTED to ErrorKind::Unsupported](https://github.com/rust-lang/rust/pull/166184)
* [Allocator: Document memory ownership, remove disjointness](https://github.com/rust-lang/rust/pull/165921)
* [Add a volatile form of write_bytes to the language (opsem, lang)](https://github.com/rust-lang/rust/issues/167074)
* [Error when `#[export_name]` is used on invalid targets](https://github.com/rust-lang/rust/pull/166351)
* [make repr_c_enums_larger_than_int deny-by-default and report-in-deps](https://github.com/rust-lang/rust/pull/166305)

##### [Cargo](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [min-publish-age: 1 yanked crate stales all unrelated crates](https://github.com/rust-lang/cargo/issues/17858)
* [fix(install)!: `install.root` is now always config relative](https://github.com/rust-lang/cargo/pull/17784)
* [fix(config)!: Don't merge alias between layers](https://github.com/rust-lang/cargo/pull/17844)
* [feat: stabilize `-Cembed-metadata=no` as rlib default behavior](https://github.com/rust-lang/cargo/pull/17533)
* [gc: track and clean whole workspace output directories](https://github.com/rust-lang/cargo/pull/17524)
* [feat(cli): Add --debug CLI flag ](https://github.com/rust-lang/cargo/pull/17830)

##### [Compiler Team](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(MCPs only)](https://forge.rust-lang.org/compiler/mcp.html)
* [Tier 3 Alpha Linux with the GCC backend](https://github.com/rust-lang/compiler-team/issues/1052)
* [Remove code for debuginfo-gdb tests on Android](https://github.com/rust-lang/compiler-team/issues/1053)

##### [Leadership Council](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Project budget request 2027](https://github.com/rust-lang/leadership-council/issues/374)

*No Items entered Final Comment Period this week for
[Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen),
[Language Team](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen),
[Language Reference](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) or
[Unsafe Code Guidelines](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).*
Let us know if you would like your PRs, Tracking Issues or RFCs to be tracked as a part of this list.

### [New and Updated RFCs](https://github.com/rust-lang/rfcs/pulls)
* *No New or Updated RFCs were created this week.*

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
* 2026-12-17 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust & AI: Show and Tell**](https://www.meetup.com/bergen-rust-new-technology/events/317552826/)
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

<!-- QOTW goes here -->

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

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
* 2026-12-10 | Hybrid (Seattle, WA, US) | [Seattle Rust User Group](https://www.meetup.com/join-srug)
    * [**December, 2026 SRUG (Seattle Rust User Group) Meetup**](https://www.meetup.com/srug-dev/events/317745780/)
* 2026-12-10 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**More actors with Tokio - Rafael Bachmann**](https://luma.com/kt4bs294)
* 2026-12-12 | Hybrid (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Hybrid (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
* 2026-12-12 | Hybrid (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12 | Virtual (Charlottesville, VA, US) | [Charlottesville Rust Meetup](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Building a Game with Rust and Bevy: Putting It All Together (Part 3)**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
* 2026-12-15 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Self-Hosting Rust on A Custom Kernel - Kirill Maksimov**](https://luma.com/6idphg8e)
* 2026-12-15 | Virtual (Washington, DC, US) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Mid-month Rustful**](https://www.meetup.com/rustdc/events/316916636/)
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
* 2027-01-05 | Virtual (London, UK) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Rust Conferences CfP session**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-06 | Virtual (Indianapolis, IN, US) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - with Social Distancing**](https://www.meetup.com/indyrs/events/wqzhftykccbjb/)

### Asia
* 2026-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**December 2026 Rustacean Meetup**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12 | Shah Alam, MY | [Rust Malaysia Meetup](https://discord.gg/Uz88bnZA3B)
    * [**Year End Hack (Rust Meetup December 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europe
* 2026-12-10 | Copenhagen, DK | [Copenhagen Rust Community](https://www.meetup.com/copenhagen-rust-community)
    * [**Rust Hack Night #13: Advent of Code, sponsored by PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2026-12-10 | Geneva, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2026-12-11 | Edinburgh, UK | [Rust and Friends](https://www.meetup.com/rust-edi)
    * [**Rust and Friends (daytime coffee)**](https://www.meetup.com/rust-and-friends/events/317712765/)
* 2026-12-17 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust & AI: Show and Tell**](https://www.meetup.com/bergen-rust-new-technology/events/317552826/)
* 2026-12-19 | Stockholm, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Ferris' Fika Forum #33**](https://www.meetup.com/stockholm-rust/events/317751018/)
* 2026-12-22 | Leipzig, DE | [Rust - Modern Systems Programming in Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig)
    * [**Topic TBD**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### North America
* 2026-12-10 | Hybrid (Seattle, WA, US) | [Seattle Rust User Group](https://www.meetup.com/join-srug)
    * [**December, 2026 SRUG (Seattle Rust User Group) Meetup**](https://www.meetup.com/srug-dev/events/317745780/)
* 2026-12-10 | Lehi, UT, US | [Utah Rust](https://www.meetup.com/utah-rust)
    * [**Three for one Rust talk night!**](https://www.meetup.com/utah-rust/events/317606311/)
* 2026-12-12 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Porter Square Rust Lunch, Dec 12**](https://www.meetup.com/bostonrust/events/317664728/)
* 2026-12-15 | San Francisco, CA, US | [San Francisco Rust Study Group](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking in Person**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-19 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Lechmere Rust Lunch, Dec 19**](https://www.meetup.com/bostonrust/events/317664732/)
* 2027-01-02 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, Jan 2**](https://www.meetup.com/bostonrust/events/317664739/)

### South America
* 2026-12-12 | Hybrid (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Hybrid (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
* 2026-12-12 | Hybrid (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Workshop de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)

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

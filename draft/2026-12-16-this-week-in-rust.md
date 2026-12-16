Title: This Week in Rust 682
Number: 682
Date: 2026-12-16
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
* [Leadership Council update (December 2026)](https://blog.rust-lang.org/inside-rust/2026/12/10/leadership-council-update/)

### Foundation

### Newsletters
* [Rust Trends Issue 89 - Rust Rewrites Got Cheap. Proving Them Didn't](https://rust-trends.com/newsletter/rust-rewrites-got-cheap-proving-them-didnt/)

### Project/Tooling Updates
* [GPUI Has Its Own Repository](https://zed.dev/blog/gpui-own-repository)

<!-- IMPORTANT NOTE: We are no longer accepting pull request submissions for the Project/Tooling Updates section.
See here for details: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observations/Thoughts
* [Rust Tokio Mutex vs Std Mutex: It's not about performance](https://pdiffley.dev/blog/rust_tokio_vs_std_mutex)
* [giong: the Rust async runtime built for the agent era](https://giong.run/)
* [Why the Rust-vs-Go Choice for Your AI Serving Layer Depends on One Question: Have You Measured a GC Pause?](https://www.thenextgentechinsider.com/posts/why-the-rust-vs-go-choice-for-your-ai-serving-layer-depends-on-one-question-have-you-measured-a-gc-p)
* [If It ain't Broke, Rewrite It in Rust](https://www.linkedin.com/pulse/aint-broke-rewrite-rust-rohit-mugalya-a-r-bf2af)
* [Should you join the Rustaceans?](https://d3nzus.github.io/posts/should-you-join-the-rustaceans/)
* [Rust needs to decentralize](https://jyn.dev/rust-needs-to-decentralize/)
* [AI Contributions to Open Source and Rust LLM Policy](https://blog.jetbrains.com/rust/2026/12/09/rust-llm-policy/)
* [Open-sourcing Infire: Lessons from building an inference engine in Rust](https://blog.cloudflare.com/open-sourcing-infire/)
* [Cross-Platform Rust Allocators: Why I Chose mimalloc Over jemalloc (+ Space Sim Benchmarks)](https://vilgelm.com/blog/19-cross-platform-rust-allocators-why-i-chose-mimalloc-over/)
* [Getting started with embedded Rust and Embassy](https://kerkour.com/embedded-rust-quickstart-embassy)

### Rust Walkthroughs
* [Expanding proc macros without executing them](https://rust-glancer.github.io/blog/expanding-proc-macros-without-executing-them/)
* [Building a chess engine in Rust: from an immature thesis to a Lichess bot](https://www.printezisn.com/blog/post/building-a-chess-engine-in-rust/)
* [An Extra 40 ms on Every Wi-Fi Request: iOS Nagle Meets Linux Delayed ACK](https://derrors.github.io/iphone-control/en/blog/linux-wifi-tcp-quickack)
* [video] [More actors with Tokio by Rafael Bachmann](https://www.youtube.com/watch?v=8yyt0HkpNJk)
* [Replacing flume made our actor mailboxes faster](https://heikoseeberger.de/2026-12-14-replacing-flume/)
* [RSPHP Part 3: C-based Macros](https://scherzer.dev/Blog/20261215-rsphp-macros-c)
* [video] [series] [Build a Wallet API in Rust — Part 11: Password Hashing and JWT Auth Done Right](https://www.youtube.com/watch?v=UKC7gNROOzE)

### Research

### Miscellaneous
* [Rustifarians or cRustacean? Rust grows ever more important in Linux](https://www.theregister.com/columnists/2026/12/12/rustifarians-or-crustacean-rust-grows-ever-more-important-in-linux/5316030)
* [Dots on Die: Measuring & Optimizing on CPU computes](https://pker.xyz/posts/simpleDots)

## Crate of the Week

This week's crate is [ferridriver](https://github.com/salamaashoush/ferridriver), a Rust implementation of the Playwright browser automation API.

Thanks to [Salama Ashoush](https://users.rust-lang.org/t/crate-of-the-week/2704/1738) for the self-suggestion!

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

630 pull requests were [merged in the last week][merged]

[merged]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-08..2026-12-15

#### Compiler
* [add syntax for temporary re-scoping operators](https://github.com/rust-lang/rust/pull/166450)
* [borrowck: use `mir_def_id` instead of `hir_id.owner.def_id` for `typeck` in mutability errors](https://github.com/rust-lang/rust/pull/167028)
* [disallow visibility on item-level const blocks](https://github.com/rust-lang/rust/pull/167046)
* [MIR move elimination (1/6): MIR preparation](https://github.com/rust-lang/rust/pull/163335)
* [suggest `const impl` instead of `impl const` in E0379](https://github.com/rust-lang/rust/pull/167508)
* [suggest `else if` for `elseif`, `elsif` and `elif`](https://github.com/rust-lang/rust/pull/167098)

#### Library
* [deprecate 'fast' floating point primitive intrinsics](https://github.com/rust-lang/rust/pull/167290)
* [drop the allocator in `Arc::into_inner` when other strong refs remain](https://github.com/rust-lang/rust/pull/167427)
* [std: stabilize `windows_unix_domain_sockets`](https://github.com/rust-lang/rust/pull/165089)

#### Cargo
* [add `availability` field to the index schema](https://github.com/rust-lang/cargo/pull/17871)
* [account for symlinks when trimming paths](https://github.com/rust-lang/cargo/pull/17882)
* [avoid toutoc bug when duplicating objects](https://github.com/rust-lang/cargo/pull/17906)
* [`builtin-dep`: Add Builtin Source and synthetic builtin packages](https://github.com/rust-lang/cargo/pull/17888)
* [`cli`: Add --debug CLI flag](https://github.com/rust-lang/cargo/pull/17830)
* [`config`: enable `flatten_help` for `cargo config`](https://github.com/rust-lang/cargo/pull/17909)
* [git cli resolve ref](https://github.com/rust-lang/cargo/pull/17881)
* [`http`: remove SSL version cap for Windows](https://github.com/rust-lang/cargo/pull/17868)
* [output the status progress bar using a single write](https://github.com/rust-lang/cargo/pull/17717)
* [prevent direct tool recursion](https://github.com/rust-lang/cargo/pull/17645)
* [`resolver`: consider availability during resolution](https://github.com/rust-lang/cargo/pull/17883)
* [`yank`: warn when no newer version is available](https://github.com/rust-lang/cargo/pull/17879)

#### Rustdoc
* [don't add extern imports to `inlined_foreigns` unless they're inlined](https://github.com/rust-lang/rust/pull/167553)
* [merge `SharedContext` into `Context`](https://github.com/rust-lang/rust/pull/167207)
* [render unsafe fields in HTML](https://github.com/rust-lang/rust/pull/167022)
* [use the correct item name when inlining docs with `::{self}`](https://github.com/rust-lang/rust/pull/167561)

#### Clippy
* [`digit_groupings`: change applicability back to MachineApplicable](https://github.com/rust-lang/rust-clippy/pull/18238)
* [`large_futures`: lint when the future is user code but the await is macro-generated](https://github.com/rust-lang/rust-clippy/pull/17698)
* [added MSRV check (≥1.100.0) to `empty_enums`](https://github.com/rust-lang/rust-clippy/pull/18249)
* [extended `get_first` lint to lint mut variant as well](https://github.com/rust-lang/rust-clippy/pull/18115)
* [fix `needless-pass-by-ref-mut` span calculation for parenthesized type](https://github.com/rust-lang/rust-clippy/pull/18129)
* [fix `nonminimal_bool` and `overly_complex_bool_expr` suggesting `||` without parentheses in let chains](https://github.com/rust-lang/rust-clippy/pull/18166)
* [fix `ptr_arg` ICE when having escaping bound vars](https://github.com/rust-lang/rust-clippy/pull/18240)
* [fix `question_mark` suggestion error when having `ref` or `ref mut` in `match`](https://github.com/rust-lang/rust-clippy/pull/18199)

#### Rust-Analyzer
* [support flycheckWorkspace runnable in rust-project.json](https://github.com/rust-lang/rust-analyzer/pull/23781)
* [fix `rustc_private` proc macro discovery when crate name contains '-'](https://github.com/rust-lang/rust-analyzer/pull/23816)
* [SCIP `enclosing_range` should be lexically enclosing](https://github.com/rust-lang/rust-analyzer/pull/23819)
* [fix panic on `self_` as a parameter name](https://github.com/rust-lang/rust-analyzer/pull/23806)
* [reject rename in braced and starred use statements](https://github.com/rust-lang/rust-analyzer/pull/23798)
* [set the never type fallback to `!`](https://github.com/rust-lang/rust-analyzer/pull/22127)
* [two small token tree perf improvements](https://github.com/rust-lang/rust-analyzer/pull/23827)

### Rust Compiler Performance Triage

<!-- Perf results go here -->

### [Approved RFCs](https://github.com/rust-lang/rfcs/commits/main)

Changes to Rust follow the Rust [RFC (request for comments) process](https://github.com/rust-lang/rfcs#rust-rfcs). These
are the RFCs that were approved for implementation this week:

* [ci: Resolve most `zizmor` findings as of `zizmor@1.32.0`](https://github.com/rust-lang/rfcs/pull/4031)

### Final Comment Period

Every week, [the team](https://www.rust-lang.org/team.html) announces the 'final comment period' for RFCs and key PRs
which are reaching a decision. Express your opinions now.

#### Tracking Issues & PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [implement `PartialEq<VecDeque<U>>` for `Vec<T>`, `&[T]`, `&mut [T]`, `[T; N]`, `&[T; N]` and `&mut [T; N]`](https://github.com/rust-lang/rust/pull/163753)
* [Register wf obligation for closure's return type](https://github.com/rust-lang/rust/pull/163365)
* [`JoinHandle::is_finished`: check if the thread has exited on Windows](https://github.com/rust-lang/rust/pull/167412)
* [JoinHandle: mention that is_finished does not account for TLS destructors](https://github.com/rust-lang/rust/pull/167397)
* [preserve alias-bound proof source when candidate merging is ambiguous](https://github.com/rust-lang/rust/pull/166614)
* [Guarantee that the global allocator never unwinds](https://github.com/rust-lang/rust/pull/164200)
* [Fix where clause parsing of type aliases & const items](https://github.com/rust-lang/rust/pull/165256)
* [std: Map `ENOPROTOOPT` and `WSAENOPROTOOPT` to `Unsupported` rather than `Uncategorized`](https://github.com/rust-lang/rust/pull/167295)
* [Tracking Issue for `OnceCell/Lock::get_mut_or_init`](https://github.com/rust-lang/rust/issues/121641)
* [fmt: Implement `Debug` for `Formatter`](https://github.com/rust-lang/rust/pull/166245)
* [rustdoc: Simplify tabs handling in "settings" popover](https://github.com/rust-lang/rust/pull/165714)
* [Document that SocketAddrV6 flowinfo is OS-dependent](https://github.com/rust-lang/rust/pull/166789)
* [Fix Command::spawn, Command::status, and Command::exec returning InvalidInput error when env with interior nul byte was added and then removed/cleared out](https://github.com/rust-lang/rust/pull/165447)
* [Stabilize feature `unix_kill_process_group`](https://github.com/rust-lang/rust/pull/166442)
* [stabilize `Box::new_uninit_in` and `Box::new_zeroed_in`](https://github.com/rust-lang/rust/pull/166148)
* [std: map Haiku's B_UNSUPPORTED to ErrorKind::Unsupported](https://github.com/rust-lang/rust/pull/166184)

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Security team charter](https://github.com/rust-lang/rfcs/pull/4032)

##### [Cargo](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [fix(install)!: `install.root` is now always config relative](https://github.com/rust-lang/cargo/pull/17784)
* [fix(config)!: Don't merge alias between layers](https://github.com/rust-lang/cargo/pull/17844)
* [feat: stabilize `-Cembed-metadata=no` as rlib default behavior](https://github.com/rust-lang/cargo/pull/17533)
* [min-publish-age: 1 yanked crate stales all unrelated crates](https://github.com/rust-lang/cargo/issues/17858)

##### [Compiler Team](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(MCPs only)](https://forge.rust-lang.org/compiler/mcp.html)
* [Add `-Z daemon` to keep rustc running as a daemon for incremental](https://github.com/rust-lang/compiler-team/issues/1059)
* [Compilation mode that collects everything from the executable crate](https://github.com/rust-lang/compiler-team/issues/1058)
* [Demote `i586-unknown-linux-{gnu,musl}` from tier 2 to tier 3](https://github.com/rust-lang/compiler-team/issues/1054)
* [Remove extra pointer indirection from `#[linkage]` extern static](https://github.com/rust-lang/compiler-team/issues/1057)
* [AST constructors](https://github.com/rust-lang/compiler-team/issues/1056)
* [Add `-Zunstable-target-features` and require it to pass unstable features in `-Ctarget-feature`](https://github.com/rust-lang/compiler-team/issues/1055)

*No Items entered Final Comment Period this week for
[Language Team](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen),
[Language Reference](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen),
[Leadership Council](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen) or
[Unsafe Code Guidelines](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).*
Let us know if you would like your PRs, Tracking Issues or RFCs to be tracked as a part of this list.

### [New and Updated RFCs](https://github.com/rust-lang/rfcs/pulls)
* [RFC: Signed registry index](https://github.com/rust-lang/rfcs/pull/4041)
* [RFC: TUF (The Update Framework) Context](https://github.com/rust-lang/rfcs/pull/4038)
* [RFC: TUF Repository](https://github.com/rust-lang/rfcs/pull/4039)
* [RFC: TUF channel manifests](https://github.com/rust-lang/rfcs/pull/4042)
* [RFC: Merkle tree registry index](https://github.com/rust-lang/rfcs/pull/4040)
* [RFC: TUF for rustup](https://github.com/rust-lang/rfcs/pull/4043)

### Project Goals

Project Goals are a way to make changes in Rust. You commit to doing the work and providing regular updates and we'll help match you up with reviewers, experts in the area and possibly even sponsors. Do you have an idea you'd like to pursue, but don't know where to start? [Propose a new goal](https://goals.rust-lang.org/how_to/propose_a_goal.html) or [talk to us on Zulip](https://rust-lang.zulipchat.com/#narrow/channel/478266-goals.2Fmeta) and we'll help you out!

#### Accepted

* [Reflect from Wasm](https://goals.rust-lang.org/2026/reflect-from-wasm.html)
* [Extend reflection for custom code analysis](https://goals.rust-lang.org/2026/extend-reflection-for-code-analysis.html)
* [Modeling downstream registry divergence](https://goals.rust-lang.org/2026/modeling-downstream-registry-divergence.html)

#### Proposed

* [Add a goal for managing the Goals program](https://github.com/rust-lang/goals/pull/889)

#### Recently Updated

* [Architectural groundwork for expansion-time evaluation](https://github.com/rust-lang/goals/issues/620#issuecomment-7588800926)
* [Async statemachine optimisation](https://github.com/rust-lang/goals/issues/623#issuecomment-7309664179)
* [BorrowSanitizer](https://github.com/rust-lang/goals/issues/624#issuecomment-7320210396)
* [build-std](https://github.com/rust-lang/goals/issues/274#issuecomment-7386541021)
* [Continue resolving `cargo-semver-checks` blockers for merging into cargo](https://github.com/rust-lang/goals/issues/104#issuecomment-7364406095)
* [crates.io hardening against supply chain attacks](https://github.com/rust-lang/goals/issues/816#issuecomment-7320022394)
* [Dictionary Passing Style Experiment](https://github.com/rust-lang/goals/issues/630#issuecomment-7387615321)
* [End-to-End Executable Rust Specification](https://github.com/rust-lang/goals/issues/749#issuecomment-7387546200)
* [Full Const Generics](https://github.com/rust-lang/goals/issues/100#issuecomment-7418509406)
* [Immobile types and guaranteed destructors](https://github.com/rust-lang/goals/issues/635#issuecomment-7418169362)
* [Implement Verifiable Mirroring Prototype](https://github.com/rust-lang/goals/issues/637#issuecomment-7403625005)
* [min type reflection](https://github.com/rust-lang/goals/issues/406#issuecomment-7393374694)
* [Next-Gen Region Constraints](https://github.com/rust-lang/goals/issues/621#issuecomment-7418930294)
* [Prepare TAIT + RTN for stabilization](https://github.com/rust-lang/goals/issues/646#issuecomment-7381337579)
* [Promoting Parallel Front End](https://github.com/rust-lang/goals/issues/121#issuecomment-7346513239)
* [Simplify the simpleinfra IaC setup](https://github.com/rust-lang/goals/issues/820#issuecomment-7351229081)
* [Stabilize the next-generation trait solver](https://github.com/rust-lang/goals/issues/113#issuecomment-7418124493)

Goal owners: want to see your goal listed here? Write an update \o/.

## Upcoming Events

Rusty Events between 2026-12-16 - 2027-01-13 🦀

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

> And now we have an entire, modern, feature complete filesystem, 100% in Rust. Oh my. I finally get to work in a language with a real type system :)

– [Kent Overstreet on his blog](https://www.patreon.com/bcachefs/posts/and-now-we-are-178028089)

Despite a lack of suggestions, llogiq is fairly pleased with his choice.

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

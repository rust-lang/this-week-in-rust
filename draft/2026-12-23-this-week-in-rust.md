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
* [crates.io: API changes for crate versions](https://blog.rust-lang.org/2026/12/18/crates-io-api-crate-versions/)
* [Announcing rustup 1.29.4](https://blog.rust-lang.org/2026/12/17/Rustup-1.29.4/)
* [Program management in Fall 2026](https://blog.rust-lang.org/inside-rust/2026/12/21/program-management-2026-fall/)

### Foundation
* [CFP is Open!](https://rustfoundation.org/media/cfp-is-open/)

### Newsletters

### Project/Tooling Updates

<!-- IMPORTANT NOTE: We are no longer accepting pull request submissions for the Project/Tooling Updates section.
See here for details: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observations/Thoughts
* [SpectreTLC: Teaching a Model Checker to Hurry Up](https://akkeshavan.github.io/ak-webpage/blog/spectretlc-teaching-a-model-checker-to-hurry-up/)
* [Rust vs Go in 2026: Why the Rewrites Happen, and What I Measured](https://caverav.cl/posts/rust-vs-go-2026/)
* [How to speed up the Rust compiler in December 2026](https://nnethercote.github.io/2026/12/22/how-to-speed-up-the-rust-compiler-in-december-2026.html)
* [2027 will be a pivotal year for Rust](https://smallcultfollowing.com/babysteps/blog/2026/12/21/reflecting-on-2026/)
* [The Rising Cost of Securing hyper](https://seanmonstar.com/blog/rising-cost-of-hyper-security/)
* [Beating optimized CUDA by 18% with ordinary Rust](https://www.vectorware.com/blog/beating-cuda-with-ordinary-rust/)
* [Linux Gave My Load Tester the Slowest Cores: Five Lessons About Rust, and One About Benchmarking](https://www.tag1.com/blog/goose-load-tester-slowest-cores/)
* [Apache Asyncband Graduates from the ASF Incubator](https://www.tisonkun.io/posts/apache-asyncband-graduation/)
* [Introducing cargo-ward: deterministic static security verification for Rust APIs](https://klarion.sh/blog/introducing-cargo-ward-static-security-verifier-for-rust)
* [A plugin system for Rust: Native Libraries vs Scripting Language vs WebAssembly](https://kerkour.com/plugin-system-rust)

### Rust Walkthroughs
* [video] [RustCurious lesson 13: Lifetimes on Types](https://www.youtube.com/watch?v=TQqLazjKhuo)
* [Splitting a Rust crate's LLVM codegen across servers without forking rustc](https://shardc.dev/blog/splitting-rustc-llvm-cgus-across-servers/)
* [Rust Declarative Macros: Tips, Tricks, and Tooling](https://sigseis.dev/articles/2026/12/15)
* [Making snow settle on other apps' windows, on macOS and Windows, from Rust](https://dev.to/nothink_5df5c6106cd93acbd/making-snow-settle-on-other-apps-windows-on-macos-and-windows-from-rust-5hb7)
* [RAM-Only Ephemeral AI Chat, SHA-Pinned Model Weights, and Hardware-Gated Vault Keys in Rust](https://vahren.rall.digital/blog/ram-only-ai-and-pinned-weights-in-rust/)
* [Exporting .docx to PDF in 10-28 ms with Pure Rust](https://bitefoundry.dev/guides/pure-rust-docx-pdf-export-skrifa-krilla)
* [Scaling a 100K-Star Rust Space Sim: rayon vs tokio vs smol, Pairing mimalloc, and Eliminating 3.25s Frame Freezes](https://vilgelm.com/blog/30-scaling-a-100k-star-rust-space-sim-rayon-vs-tokio-vs-smol/)
* [Lock-free load balancers that forget their state](https://cab-ingenierie.com/en/labs/lock-free-load-balancers-stoa-gateway)
* [video] [series] [Build a Wallet API in Rust — Part 15: Background Jobs with Tokio](https://www.youtube.com/watch?v=bGANe8rddgI)

### Research
* [Diesel User Survey](https://cryptpad.fr/form/#/2/form/view/p0lmiZqtL2DIAoraUh-ss+d8k-ABhWH5zn2Q9Ka1nNU/)

### Miscellaneous
* [Rust SR-IOV & VFIO Infrastructure Coming For Linux 7.5](https://www.phoronix.com/news/Linux-7.5-Rust-SR-IOV-VFIO)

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

*No calls for testing were issued this week by
[Rust](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen),
[Cargo](https://github.com/rust-lang/cargo/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen),
[Rustup](https://github.com/rust-lang/rustup/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen) or
[Rust language RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing%20state%3Aopen).*

[Let us know](https://github.com/rust-lang/this-week-in-rust/issues) if you would like your feature to be tracked as a part of this list.

## Call for Participation - Events

Are you a new or experienced speaker looking for a place to share something cool? This section highlights events that are being planned and are accepting submissions to join their event as a speaker.

* [**RustConf 2027**](https://sessionize.com/rustconf-2027/) | 2027-02-16 | Vancouver, BC, Canada & Online | 2027-09-07 - 2027-09-10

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

A relatively quiet week, with the bigger improvements caused by a bump in `smallvec` and by replacing a HashMap with a IndexVec.
The regressions in rustdoc are caused by adding a new notable trait, and are being looked in to.

Triage done by **@JonathanBrouwer**.
Revision range: [5ec8cf47..361f5fbf](https://perf.rust-lang.org/?start=5ec8cf47b045e3edffe3b65a1df6f3271c15833f&end=361f5fbf3dfb9e552d9871f22b6633d0bdbcde50&absolute=false&stat=instructions%3Au)

**Summary**:

| (instructions:u)                   | mean  | range           | count |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regressions ❌ <br /> (primary)    | 0.4%  | [0.1%, 1.0%]    | 13    |
| Regressions ❌ <br /> (secondary)  | 1.0%  | [0.1%, 9.4%]    | 50    |
| Improvements ✅ <br /> (primary)   | -0.9% | [-23.6%, -0.2%] | 194   |
| Improvements ✅ <br /> (secondary) | -2.3% | [-39.1%, -0.1%] | 172   |
| All ❌✅ (primary)                 | -0.9% | [-23.6%, 1.0%]  | 207   |


4 Regressions, 3 Improvements, 9 Mixed; 5 of them in rollups
196 artifact comparisons made in total

[Full report here](https://github.com/rust-lang/rustc-perf/blob/5efa305bf0723f32448f115c2256acdc3055123e/triage/2026/2026-12-21.md)

### [Approved RFCs](https://github.com/rust-lang/rfcs/commits/main)

Changes to Rust follow the Rust [RFC (request for comments) process](https://github.com/rust-lang/rfcs#rust-rfcs). These
are the RFCs that were approved for implementation this week:

* [Security team charter](https://github.com/rust-lang/rfcs/pull/4032)

### Final Comment Period

Every week, [the team](https://www.rust-lang.org/team.html) announces the 'final comment period' for RFCs and key PRs
which are reaching a decision. Express your opinions now.

#### Tracking Issues & PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [Reject invalid environment keys](https://github.com/rust-lang/rust/pull/166899)
* [fix `core::ffi::*` types for UEFI targets](https://github.com/rust-lang/rust/pull/166571)
* [`JoinHandle::is_finished`: check if the thread has exited on Windows](https://github.com/rust-lang/rust/pull/167412)
* [stabilize c-variadic definitions on sparc](https://github.com/rust-lang/rust/pull/167474)
* [Register wf obligation for closure's return type](https://github.com/rust-lang/rust/pull/163365)

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Funding team charter](https://github.com/rust-lang/rfcs/pull/4029)

##### [Cargo](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [min-publish-age: 1 yanked crate stales all unrelated crates](https://github.com/rust-lang/cargo/issues/17858)

##### [Compiler Team](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(MCPs only)](https://forge.rust-lang.org/compiler/mcp.html)
* [Add `-Z daemon` to keep rustc running as a daemon for incremental](https://github.com/rust-lang/compiler-team/issues/1059)
* [Compilation mode that collects everything from the executable crate](https://github.com/rust-lang/compiler-team/issues/1058)

##### [Leadership Council](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [2027 Project Budget initial allocation](https://github.com/rust-lang/leadership-council/issues/378)

##### [Unsafe Code Guidelines](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [What are the validity requirements of wide pointers/references with `dyn Trait` tail?](https://github.com/rust-lang/unsafe-code-guidelines/issues/516)

*No Items entered Final Comment Period this week for
[Language Team](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) or
[Language Reference](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).*
Let us know if you would like your PRs, Tracking Issues or RFCs to be tracked as a part of this list.

### [New and Updated RFCs](https://github.com/rust-lang/rfcs/pulls)
* *No New or Updated RFCs were created this week.*

## Upcoming Events

Rusty Events between 2026-12-23 - 2027-01-20 🦀

### Virtual
* 2026-12-21 - 2027-01-02 | Virtual | [virtax](https://github.com/boxd-sh/virtax)
    * [**virtax Holiday Hackathon**](https://virtax.dev/hackathon/)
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
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/316292872/)

### Europe
* 2027-01-12 | Luzern, CH | [Rust Talks Luzern](https://rust-luzern.ch/)
    * [**Rust Talks Luzern at ERNI**](https://rust-luzern.ch/)
* 2027-01-14 | Geneva, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2027-01-19 | Zürich, CH | [Rust Zürisee](https://www.meetup.com/rust-zurich)
    * [**Rust and Robotics**](https://www.meetup.com/rust-zurich/events/317759155/)

### North America
* 2027-01-02 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, Jan 2**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**January Monthly Social**](https://www.meetup.com/rust-montreal/events/317840011/)
* 2027-01-07 | Saint Louis, MO, US | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Rust iterators and streams**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, Jan 9**](https://www.meetup.com/bostonrust/events/317664743/)
* 2027-01-16 | Boston, MA, US | [Boston Rust Meetup](https://www.meetup.com/bostonrust)
    * [**Somerville Union Square Rust Lunch, Jan 16**](https://www.meetup.com/bostonrust/events/317664747/)
* 2027-01-19 | San Francisco, CA, US | [San Francisco Rust Study Group](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking in Person**](https://www.meetup.com/san-francisco-rust-study-group/events/317783097/)
* 2027-01-20 | Hybrid (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/316292872/)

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

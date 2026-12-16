# TWIR Events

Check or update the Upcoming Events section of a This Week in Rust draft.
Use your draft's path:

```sh
cargo run -- lint --draft ../../draft/example.md
cargo run -- update --draft ../../draft/example.md
```

By default, `update` only cleans up existing listings. Add `--event-sources`
to fetch and merge new events. Either way, `update` removes out-of-range
listings and empty regions, and writes only if the result passes lint.

## Fetch events

To fetch Meetup and Luma events using the included configuration:

```sh
cargo run -- update --draft ../../draft/example.md \
  --event-sources rust-event-sources.json
```

Use [rust-event-sources.json](rust-event-sources.json) as a configuration
example. Either provider's list can be empty. Meetup requires these
variables; Luma needs no credentials:

```sh
export MEETUP_PRIVATE_KEY="$HOME/..."
export MEETUP_AUTHORIZED_MEMBER_ID="..."
export MEETUP_CLIENT_KEY="..."
```

Set `MEETUP_SIGNING_KEY_ID` if your Meetup OAuth client requires key selection.
If collection fails, the draft is unchanged. Add `--debug` to see collection
and filtering details, or pass `--help` for command options.

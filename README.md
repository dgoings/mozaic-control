# Control for Mozaic

A [Mozaic](https://github.com/autumn-air/mozaic) extension that puts what needs you, and every agent session, in one app. Under Needs you are the approvals, questions and failures waiting on you, each with its own answers. Under Sessions is each agent session, which agent runs it, where it runs, and how it stands, so you can stop the ones you aren't using and free your Mac's memory.

It needs the [dgoings/mozaic](https://github.com/dgoings/mozaic) fork for now. See Needs.

## Install

```
mozaic ext add https://github.com/dgoings/mozaic-control
```

Mozaic builds it, shows what it can do, and asks before adding it.

## What it adds

- A **Control** app in the left sidebar, with a count of what needs you on its button.
- **Needs you**: each signal that attention keeps, with its own answer buttons, a way to open its panel, and Dismiss.
- **Sessions**: each agent session, grouped by workspace, with its agent, where it runs (Laptop, Cloud, or the sandbox's name), whether it is running, waiting on you, stopped, ended or failed, and since when. A line under the list counts the running, stopped and waiting ones.
- Buttons on a session: **Stop** (keeps the conversation and frees the memory), **Resume**, **End** (asks first), and **Move to the cloud** for a session that runs in a DS9 sandbox on this Mac.
- Two queries other extensions can ask, `seen` and `known`, and two facts it records, `control-seen` and `actions-known`.

## What it can do on your Mac

It runs `/bin/date` to read this computer's time zone, and nothing else. It starts no other process and reads no files.

## How it behaves

- It listens to agent and attention, waits a second so a burst of changes counts once, then lists signals and sessions and records `control-seen`. It records nothing when the lists haven't changed.
- It keeps at most 200 signals and 200 sessions.
- A signal's title is kept in Mozaic's event log, as attention keeps it. What an agent was asked or said is never kept.
- Its buttons ask other extensions to do the work. It shows Stop, Resume and End only when the agent extension offers `stop-session`, `resume-wanted` and `end-session`, and Move to the cloud only when `deckard:ds9` offers `move-sandbox`. Stop shows only for a session that is running and not waiting on you.
- It names `deckard:ds9` in a request, softly: with no DS9 installed, there is no Move to the cloud button and nothing else changes.

## Needs

Mozaic with the extension store (`mozaic ext add`), and the `agent`, `attention` and `catalog` extensions that come with it.

It also needs the [dgoings/mozaic](https://github.com/dgoings/mozaic) fork for now, because it uses parts of the `agent` extension that plain Mozaic doesn't have yet. It imports `mozaic:agent@0.14.0`, and plain Mozaic ships 0.13.0. What plain Mozaic lacks:

- Facts: `session-live`, `session-down` and `session-stopped`.
- Query: `sessions`, with its `session-row` record (and the `session-state` and `session-down-how` types it uses).
- Requests: `stop-session` and `end-session`.

It also reads the `place` field that the fork adds to `session-row`. `resume-wanted` is in plain Mozaic too.

For Move to the cloud it needs `deckard:ds9`, which is optional.

## Develop

Clone this into your extensions folder (`~/.config/mozaic/extensions/control`), then:

```
mozaic build     # builds folds.wasm and reactor.wasm here
mozaic test      # builds, then runs the tests
```

Build and test with `MOZAIC_SDK` pointing at a checkout of the [dgoings/mozaic](https://github.com/dgoings/mozaic) fork. The tests also load the `attention`, `agent`, `terminal` and `catalog` extensions from that checkout.

## License

Apache-2.0, the same as Mozaic.

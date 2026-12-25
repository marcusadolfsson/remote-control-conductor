<p align="center">
  <img alt="Remote Control Conductor" src="apps/ai-profiles/public/icon.svg" width="96">
</p>

<h1 align="center">Remote Control Conductor</h1>

<p align="center">
  <b>Keep Claude Code Remote Control running on your servers, and work from anywhere.</b><br>
  A Mac app and a small Linux server for Claude Code Remote Control servers,<br>
  across your projects and your personal, work and client accounts.
</p>

<p align="center">
  <a href="https://github.com/marcusadolfsson/remote-control-conductor/releases/latest"><b>Download for macOS</b></a>
  &nbsp;·&nbsp;
  <a href="#getting-started">Getting started</a>
  &nbsp;·&nbsp;
  <a href="#let-claude-do-it">MCP server</a>
</p>

<p align="center">
  <img alt="A profile on a Linux server, FOAWA on xjopa1" src="docs/screenshots/remote-profile.png" width="860">
</p>

## Why

I run Claude Code on a few Linux machines: a VM in the cloud, a box at the office, a container on my
NAS. With Remote Control I can start and pick up sessions there from the Claude app on my phone or my
Mac, which is wonderful. But each machine needs `claude remote-control` running in the right folders,
under the right account, restarted when Claude Code updates. That someone was me, in a lot of ssh
sessions.

Remote Control Conductor does that part. A small server runs on each Linux machine, and the Mac app talks
to all of them, so every Remote Control server on every machine is in one sidebar. You start, stop and
restart them from there, and start and work in sessions wherever you like, through Claude's own apps.

It's for Claude Code CLI on servers, and on your Mac. Remote Control between Claude Desktop installs
already works well on its own.

## How it's organised

It's built for working on several projects with different Claude accounts: a personal account, a work
account, an account for a particular client or project.

On your Mac, each of your Claude accounts gets a **desktop profile**, its own Claude app. That's where a
session on that account opens when you click *Open in Claude*. Claude on iOS natively supports multiple
accounts.

On a server, each **profile** gets its own Claude Code folder, with its own sessions, memory
and sign-in. Mine are called things like `brain`, `foawa` and `home-assistant`. Several profiles can share
one account. A profile runs **Remote Control servers**, one per folder, and the Claude apps on your devices
start sessions in those folders.

To move a profile to a different Claude account, say from personal to work, you don't move anything. You
**switch the profile's account**: it signs out and signs in as the other account, with its folders and
sessions where they are. Your other profiles don't notice.

## What it's like to use

**Starting a server.** Pick a profile, click *Start server…*, choose a folder, and `claude remote-control`
starts there in its own tmux window. The folder shows up in the Claude app on your phone a few seconds
later, ready for new sessions. If the machine reboots, the servers that were running come back by
themselves. Each server lists the sessions it's serving, and one click opens a session in the Claude app
for that account on your Mac.

**Your Mac too.** Each Claude profile on your Mac can run Remote Control servers the same way, in as many
folders as you like (Claude Desktop stops at 6), and they come back after a restart. *Share this Mac* lets
Conductor on another Mac add this one as a host.

**Signing in.** Adding a profile to a server, or switching its account, opens Claude's usual sign-in
page in your Mac's browser. You sign in there and paste the code back into the app. No ssh, no browser on
the server, no copying long links out of a terminal.

<p align="center">
  <img alt="Switching FOAWA to another account" src="docs/screenshots/switch-account.png" width="720">
</p>

**When Claude Code updates.** It updates itself on the server, but a running Remote Control server keeps
the old version until it restarts. The app marks those servers, and *Restart to update* brings them back
on the new version.

**When something's stuck.** Sometimes a server stops at a question before it gets going, such as whether
to trust its folder. You can see its tmux window right in the app and answer it there, or open it in
Terminal over ssh.

## Let Claude do it

The app is also an MCP server, so you can ask Claude Desktop or Claude Code to do any of this: *"which
Remote Control servers are on xjopa1?"*, *"start one for foawa in /www/site"*, *"what's the vb4 server
stuck on?"*, *"switch foawa to my work account"*. Claude starts the server itself when it needs it, so
the app doesn't even have to be open.

To set it up, go to **Settings → MCP server** and click *Add to my Claude profiles*. Or add it by hand:

```sh
claude mcp add --scope user remote-control-conductor -- '/Applications/Remote Control Conductor.app/Contents/MacOS/remote-control-conductor' mcp
```

## Getting started

You'll need a Mac, and one or more Linux machines (x86_64 or arm64) with tmux 3.0 or newer and Claude
Code. The Mac and the servers have to be on the same Tailnet, WireGuard VPN or LAN. The server isn't
meant to face the internet, and by default it only answers Tailscale, WireGuard and the machine itself.

**1. Install the app.** Download the `.dmg` from
[Releases](https://github.com/marcusadolfsson/remote-control-conductor/releases/latest) and drag
*Remote Control Conductor* to Applications. It's signed and notarized.

**2. Install the server** on each Linux machine:

```sh
sudo apt install tmux
curl -fsSL https://claude.ai/install.sh | bash
mkdir -p ~/.local/bin && curl -fsSL https://github.com/marcusadolfsson/remote-control-cli-servers/releases/latest/download/remote-control-conductor-server-$(uname -m)-linux -o ~/.local/bin/remote-control-conductor-server && chmod +x ~/.local/bin/remote-control-conductor-server
remote-control-conductor-server setup
```

`setup` checks tmux and Claude Code, asks which networks may connect, installs itself as a service that
survives reboots, and ends with a pairing code.

**3. Pair.** In the app, open **Settings → Remote hosts → Pair a host** and paste the code. The same steps
are in the app under *How to set up a host*.

<p align="center">
  <img alt="Settings, Remote hosts, with the setup guide" src="docs/screenshots/remote-setup-guide.png" width="720">
</p>

Later on, `remote-control-conductor-server doctor` checks an install, `pair` makes a new code, and
`revoke` cuts a Mac off. The app doesn't update itself; new versions are on the Releases page.

## Security

The server speaks HTTPS with its own certificate, and the pairing code carries that certificate's
fingerprint, so your Mac trusts that server and nothing else. A pairing code works once, for ten minutes.
The token it's exchanged for stays in your Keychain, and the server only keeps a hash of it. Connections
from addresses you haven't allowed are dropped before they get anywhere, and failed attempts are
rate-limited. On the server, `claude` and tmux are always started directly, never through a shell, and the
app only types into windows the server opened itself.

## How it compares

There are good tools near this. Account switchers like
[clauth](https://github.com/uwuclxdy/clauth) and
[ClaudeCodeMultiAccounts](https://github.com/Leuconoe/ClaudeCodeMultiAccounts) change which account a
terminal uses, but they don't know about sessions. Session managers like
[happy](https://github.com/slopus/happy), [Claude Code UI](https://github.com/siteboon/claudecodeui),
[claude-squad](https://github.com/smtg-ai/claude-squad), [ccmanager](https://github.com/kbwo/ccmanager),
[hive](https://github.com/latagore/hive) and [remy](https://github.com/padamchopra/remy) run or mirror
sessions, mostly for one account and through a client of their own.

Remote Control Conductor sits between them: every server, project and account in one place, accounts you
can switch without losing a session, and no new client to learn, because you keep working in Claude's own
apps.

## Built on ai-profiles

This started as a fork of [ai-profiles](https://github.com/bartekczyz/ai-profiles) by Bartek Czyż, the
macOS app for running several Claude accounts side by side. It keeps ai-profiles' per-account Claude apps,
and leaves out the rest (usage, the session browser, ChatGPT) to stay about Remote Control.
Like ai-profiles, it's MIT-licensed and keeps its copyright notice (see [LICENSE](LICENSE)).

It branched from ai-profiles 1.4.0. Changes on the Mac side were proposed upstream, one pull request
each:

| PR | What it adds | Status |
|---|---|---|
| [#47](https://github.com/bartekczyz/ai-profiles/pull/47) | Security hardening | merged |
| [#48](https://github.com/bartekczyz/ai-profiles/pull/48) | Each Claude Desktop profile gets its own Claude Code config | merged |
| [#49](https://github.com/bartekczyz/ai-profiles/pull/49) | The default profile can be renamed | merged |
| [#50](https://github.com/bartekczyz/ai-profiles/pull/50) | Sessions: list, move, archive, restore | built on in [#66](https://github.com/bartekczyz/ai-profiles/pull/66), merged |
| [#51](https://github.com/bartekczyz/ai-profiles/pull/51) | A color and ⌘1 for the default profile | open |
| [#53](https://github.com/bartekczyz/ai-profiles/pull/53) | The account a profile is signed in under | merged |
| [#61](https://github.com/bartekczyz/ai-profiles/pull/61) | Claude's Dock icon says what it costs Cowork | merged |
| [#63](https://github.com/bartekczyz/ai-profiles/pull/63) | Apps start without the config home ai-profiles was started with | merged |

## Building from source

```sh
git clone https://github.com/marcusadolfsson/remote-control-conductor.git
cd remote-control-conductor
pnpm install
pnpm --filter ai-profiles tauri build
```

The `.app` ends up in `apps/ai-profiles/src-tauri/target/release/bundle/macos/`, with the `.dmg` next to it
in `dmg/`. A local build isn't notarized, so macOS asks the first time you open it: right-click the app,
then Open.

The Linux server lives in [Remote Control CLI Servers](https://github.com/marcusadolfsson/remote-control-cli-servers),
with the Claude Code plugin, and its releases have the binaries. The app builds against that server's crates, at
the tag set in `apps/ai-profiles/src-tauri/Cargo.toml`. To build the server yourself, run
`cargo install --locked --git https://github.com/marcusadolfsson/remote-control-cli-servers remote-control-conductor-server`
on the machine itself.

To run the tests, use `cargo test` and `cargo clippy --all-targets -- -D warnings` in
`apps/ai-profiles/src-tauri`, and `pnpm test` in `apps/ai-profiles`. On Node 25 and later, vitest needs
`NODE_OPTIONS=--no-experimental-webstorage`.

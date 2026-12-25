// SPDX-License-Identifier: MIT

//! The tools: each a thin call into what the app's own commands call, with
//! names in and compact JSON out.

use conductor_core::api::{RcServer, RemoteSession, StartRcServerRequest, WindowKey};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

use super::refs::{self, LocalProfile, SessionName, Target};
use crate::accounts::AccountStatus;
use crate::app_kind::AppKind;
use crate::error::{AppError, AppResult};
use crate::local_rc;
use crate::remote::hosts::{HostList, RemoteHost};
use crate::remote::{self, open_in_claude, secrets};

/// What a tool hands back: JSON for Claude, or a sentence saying why not.
type Outcome = Result<Value, String>;

/// How long `list_profiles` waits on one host before calling it offline.
const HOST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);

const INSTRUCTIONS: &str = "\
Remote Control Conductor runs Claude Code Remote Control servers (`claude remote-control` in a \
folder, in tmux) on this Mac and on paired Linux hosts, so the Claude apps can start sessions in \
those folders. Start with list_profiles. A profile on this Mac is named by its name (\"Marcus1\"); \
an account on a host is written host/account (\"xjopa1/marcus1\"). A server is named by its pid, \
its name, or its folder. list_rc_servers shows each server with the sessions it serves; a session \
is named by its id, an id prefix of 8+ characters, or its exact title. To put a profile on a host \
on another account, switch_account (then finish_sign_in) signs it in as that account.";

#[derive(Clone)]
pub struct AiProfiles {
    tool_router: ToolRouter<Self>,
}

impl AiProfiles {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

// ---- Parameters -----------------------------------------------------------

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProfileParams {
    /// A profile on this Mac ("Marcus1"), or an account on a host ("xjopa1/marcus1").
    pub profile: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct HostParams {
    /// A paired host, by its label or host name ("xjopa1").
    pub host: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FoldersParams {
    /// A paired host, by its label or host name ("xjopa1").
    pub host: String,
    /// The folder to list; the account's home when left out.
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SessionParams {
    /// An account on a host ("xjopa1/marcus1").
    pub profile: String,
    /// The session's id, an id prefix of 8+ characters, or its exact title.
    pub session: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StartServerParams {
    /// A profile on this Mac ("Marcus1"), or an account on a host ("xjopa1/marcus1").
    pub profile: String,
    /// The folder its sessions start in, absolute or ~-relative.
    pub folder: String,
    /// What the Claude apps call it. The folder's name when left out.
    pub name: Option<String>,
    /// Give each session a git worktree of its own instead of the folder itself. The folder must be a git repository. Default false.
    #[serde(default)]
    pub worktree: bool,
    /// Answer Claude's "do you trust this folder?" for it. It can't connect until that's answered. Default true.
    pub trust_folder: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ServerParams {
    /// A profile on this Mac ("Marcus1"), or an account on a host ("xjopa1/marcus1").
    pub profile: String,
    /// The server: its pid, its name, or its folder.
    pub server: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum KeyParam {
    /// A named key, as tmux knows it: Enter, Escape, Tab, Up, Down, Left, Right, BSpace, C-c.
    Key { key: String },
    /// Literal text, typed as is. Send {"key": "Enter"} after it to submit.
    Text { text: String },
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendKeysParams {
    /// A profile on this Mac ("Marcus1"), or an account on a host ("xjopa1/marcus1").
    pub profile: String,
    /// The server: its pid, its name, or its folder. It must run in a window this app or the host started.
    pub server: String,
    /// What to send, in order.
    pub keys: Vec<KeyParam>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FinishSignInParams {
    /// The profile on a host that switch_account signed out ("xjopa1/marcus1").
    pub profile: String,
    /// The login_id switch_account returned.
    pub login_id: String,
    /// The code the sign-in page showed after signing in.
    pub code: String,
}

// ---- Tools ----------------------------------------------------------------

#[tool_router]
impl AiProfiles {
    #[tool(
        description = "Every profile: the Claude profiles on this Mac, with the account each is signed in to, and each paired host's Claude Code accounts.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_profiles(&self) -> Result<CallToolResult, McpError> {
        reply(list_profiles().await)
    }

    #[tool(
        description = "A host's machine: its name, Claude Code and tmux versions, and where its accounts live.",
        annotations(read_only_hint = true)
    )]
    async fn host_info(
        &self,
        Parameters(params): Parameters<HostParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(host_info(&params.host).await)
    }

    #[tool(
        description = "The folders in a folder on a host, to pick where a Remote Control server starts.",
        annotations(read_only_hint = true)
    )]
    async fn list_folders(
        &self,
        Parameters(params): Parameters<FoldersParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(list_folders(&params.host, params.path.as_deref()).await)
    }

    #[tool(
        description = "A profile's Remote Control servers: folder, name, how sessions are placed, its claude.ai page, whether it waits on someone in its window (attention), and whether it waits on a restart to take an installed Claude Code update. On a host also the sessions each serves, with their Remote Control links.",
        annotations(read_only_hint = true)
    )]
    async fn list_rc_servers(
        &self,
        Parameters(params): Parameters<ProfileParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(list_rc_servers(&params.profile).await)
    }

    #[tool(
        description = "Start a Remote Control server in a folder, in tmux, so the Claude apps on any device can start sessions there. Finds the one already running in the folder instead of starting another. Reports anything it waits on (attention).",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn start_rc_server(
        &self,
        Parameters(params): Parameters<StartServerParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(start_rc_server(params).await)
    }

    #[tool(
        description = "Stop a Remote Control server: the Claude apps can no longer start sessions in its folder, and the sessions it serves stop answering. Starting one there again within a few hours brings them back.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn stop_rc_server(
        &self,
        Parameters(params): Parameters<ServerParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(stop_rc_server(&params.profile, &params.server).await)
    }

    #[tool(
        description = "What a Remote Control server's tmux window shows right now, as text: to see why it hasn't connected, or what it's asking.",
        annotations(read_only_hint = true)
    )]
    async fn read_window(
        &self,
        Parameters(params): Parameters<ServerParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(read_window(&params.profile, &params.server).await)
    }

    #[tool(
        description = "Type into a Remote Control server's tmux window: named keys and literal text, in order. Returns what the window shows afterwards.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn send_to_window(
        &self,
        Parameters(params): Parameters<SendKeysParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(send_to_window(params).await)
    }

    #[tool(
        description = "Open a host session's Remote Control conversation on this Mac: in the Claude app of the profile signed in to the same account, else on claude.ai. Also returns the link, for the phone.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn open_in_claude(
        &self,
        Parameters(params): Parameters<SessionParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(open_session_in_claude(&params.profile, &params.session).await)
    }

    #[tool(
        description = "Open a profile's Claude desktop app on this Mac, or bring it forward if it's running.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn open_profile(
        &self,
        Parameters(params): Parameters<ProfileParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(open_profile(&params.profile).await)
    }

    #[tool(
        description = "Switch a profile on a host to another Claude account (personal, work, a client's): it signs out, and a sign-in page opens in this Mac's browser. Sign in there as the other account, then pass the code the page shows to finish_sign_in. Other profiles aren't touched.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn switch_account(
        &self,
        Parameters(params): Parameters<ProfileParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(switch_account(&params.profile).await)
    }

    #[tool(
        description = "Finish a switch_account (or any sign-in on a host): hand over the code the sign-in page showed. Says which account the profile is now signed in to.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn finish_sign_in(
        &self,
        Parameters(params): Parameters<FinishSignInParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(finish_sign_in(params).await)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AiProfiles {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "remote-control-conductor",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}

// ---- Plumbing -------------------------------------------------------------

fn reply(outcome: Outcome) -> Result<CallToolResult, McpError> {
    Ok(match outcome {
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&without_nulls(value)).unwrap_or_default(),
        )]),
        Err(message) => CallToolResult::error(vec![ContentBlock::text(message)]),
    })
}

/// Pure: `value` without its null fields, which only cost Claude tokens.
fn without_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(key, value)| (key, without_nulls(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(without_nulls).collect()),
        other => other,
    }
}

/// A sentence for Claude, from the app's error.
fn why(error: AppError) -> String {
    match error {
        AppError::Remote { code, message } => format!("{message} ({code})"),
        other => other.message(),
    }
}

fn to_json(value: impl serde::Serialize) -> Outcome {
    serde_json::to_value(value).map_err(|err| err.to_string())
}

/// Run blocking work (reading profiles, tmux, opening apps) off the async
/// threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|err| format!("it stopped unexpectedly: {err}"))?
        .map_err(why)
}

fn hosts() -> Result<Vec<RemoteHost>, String> {
    HostList::default_list()
        .and_then(|list| list.load())
        .map_err(why)
}

fn host_list() -> Result<HostList, String> {
    HostList::default_list().map_err(why)
}

/// A profile on this Mac, with what `list_profiles` says about it.
pub(super) struct LocalEntry {
    pub(super) profile: LocalProfile,
    pub(super) desktop: bool,
    pub(super) cli: bool,
}

/// Every Claude profile on this Mac: the stock install first, as the sidebar
/// orders it, then the managed profiles.
pub(super) fn local_entries() -> AppResult<Vec<LocalEntry>> {
    let names = crate::app_state::load()
        .map(|state| state.default_profile_names)
        .unwrap_or_default();
    let mut entries = Vec::new();
    if let Ok(install) = crate::commands::detect_existing_install(AppKind::Claude) {
        let (desktop, cli) = (install.gui_path.is_some(), install.cli_path.is_some());
        if desktop || cli {
            let app_name = AppKind::Claude.spec().display_name;
            entries.push(LocalEntry {
                profile: LocalProfile {
                    id: crate::app_kind::default_id(AppKind::Claude),
                    name: names
                        .get(&AppKind::Claude)
                        .cloned()
                        .unwrap_or_else(|| "Default".to_owned()),
                    aliases: vec![
                        format!("Default {app_name}"),
                        app_name.to_owned(),
                        "Default".to_owned(),
                    ],
                },
                desktop,
                cli,
            });
        }
    }
    for profile in crate::profiles::load()? {
        if profile.app != AppKind::Claude {
            continue;
        }
        entries.push(LocalEntry {
            profile: LocalProfile {
                id: profile.id.clone(),
                name: profile.name.clone(),
                aliases: vec![profile.slug.clone()],
            },
            desktop: profile.surfaces.gui,
            cli: profile.surfaces.cli,
        });
    }
    Ok(entries)
}

async fn target(reference: &str) -> Result<Target, String> {
    let locals = blocking(local_entries)
        .await?
        .into_iter()
        .map(|entry| entry.profile)
        .collect::<Vec<_>>();
    refs::profile(reference, &locals, &hosts()?)
}

/// For tools that only work on a host.
async fn remote_target(reference: &str) -> Result<(String, String, String), String> {
    match target(reference).await? {
        Target::Remote {
            host_id,
            host_label,
            account,
        } => Ok((host_id, host_label, account)),
        Target::Local { name, .. } => Err(format!(
            "{name} is a profile on this Mac: this works on an account on a host (host/account)."
        )),
    }
}

async fn remote_sessions(host_id: &str, account: &str) -> Result<Vec<RemoteSession>, String> {
    remote::sessions(&host_list()?, secrets::store(), host_id, account)
        .await
        .map_err(why)
}

async fn remote_session(
    host_id: &str,
    account: &str,
    reference: &str,
) -> Result<RemoteSession, String> {
    let all = remote_sessions(host_id, account).await?;
    let names: Vec<SessionName> = all
        .iter()
        .map(|session| SessionName {
            id: &session.id,
            title: session.title.as_deref(),
        })
        .collect();
    let id = refs::session(reference, &names)?;
    Ok(all
        .into_iter()
        .find(|session| session.id == id)
        .expect("the session just resolved"))
}

// ---- Handlers -------------------------------------------------------------

async fn list_profiles() -> Outcome {
    let local = blocking(|| {
        let entries = local_entries()?;
        Ok(entries
            .into_iter()
            .map(|entry| {
                let account = crate::accounts::read(&entry.profile.id)
                    .ok()
                    .and_then(|status| match status {
                        AccountStatus::SignedIn { account } => serde_json::to_value(account).ok(),
                        AccountStatus::SignedOut => Some(json!("signed out")),
                        AccountStatus::Unknown => None,
                    });
                json!({
                    "profile": entry.profile.name,
                    "id": entry.profile.id,
                    "account": account,
                    "desktop": entry.desktop,
                    "cli": entry.cli,
                })
            })
            .collect::<Vec<_>>())
    })
    .await?;

    let mut tasks = tokio::task::JoinSet::new();
    for (index, host) in hosts()?.into_iter().enumerate() {
        tasks.spawn(async move {
            let accounts = async {
                let list = HostList::default_list()?;
                remote::accounts(&list, secrets::store(), &host.id).await
            };
            let answer = tokio::time::timeout(HOST_TIMEOUT, accounts).await;
            let value = match answer {
                Ok(Ok(accounts)) => json!({
                    "host": host.label,
                    "online": true,
                    "accounts": accounts.iter().map(|account| json!({
                        "profile": format!("{}/{}", host.label, account.name),
                        "account": account.account,
                        "signedIn": account.signed_in,
                    })).collect::<Vec<_>>(),
                }),
                Ok(Err(error)) => {
                    json!({ "host": host.label, "online": false, "error": why(error) })
                }
                Err(_) => json!({ "host": host.label, "online": false, "error": "no answer" }),
            };
            (index, value)
        });
    }
    let mut remote: Vec<(usize, Value)> = tasks.join_all().await;
    remote.sort_by_key(|(index, _)| *index);
    Ok(json!({
        "local": local,
        "hosts": remote.into_iter().map(|(_, value)| value).collect::<Vec<_>>(),
    }))
}

async fn host_info(name: &str) -> Outcome {
    let all = hosts()?;
    let host = refs::remote_host(name, &all)?;
    to_json(
        remote::info(&host_list()?, secrets::store(), &host.id)
            .await
            .map_err(why)?,
    )
}

async fn list_folders(name: &str, path: Option<&str>) -> Outcome {
    let all = hosts()?;
    let host = refs::remote_host(name, &all)?;
    to_json(
        remote::dirs(&host_list()?, secrets::store(), &host.id, path)
            .await
            .map_err(why)?,
    )
}

/// Pure: `path` is `folder` or inside it (a server's worktrees live under its folder).
fn within(path: &str, folder: &str) -> bool {
    let root = folder.trim_end_matches('/');
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Pure: the server serving `session`, if any: a running served session whose
/// folder is one server's folder, or inside it. The deepest folder wins when
/// servers nest. As the app's `served.ts`.
fn serving<'a>(session: &RemoteSession, servers: &'a [RcServer]) -> Option<&'a RcServer> {
    let cwd = session
        .cwd
        .as_deref()
        .filter(|_| session.running && session.served)?;
    servers
        .iter()
        .filter(|server| within(cwd, &server.folder))
        .max_by_key(|server| server.folder.len())
}

/// Pure: a served session, as the tools show it.
fn served_json(session: &RemoteSession) -> Value {
    let link = session
        .bridge_session_id
        .as_deref()
        .and_then(|bridge| open_in_claude::links(bridge).ok())
        .map(|(_, web)| web);
    json!({
        "id": session.id,
        "title": session.title,
        "folder": session.cwd,
        "updated": session.updated_at,
        "remoteControl": session.remote_control,
        "link": link,
    })
}

/// Pure: a server, as the tools show it, with the sessions it serves.
fn server_json(server: &RcServer, sessions: &[RemoteSession], all: &[RcServer]) -> Value {
    let served: Vec<Value> = sessions
        .iter()
        .filter(|session| serving(session, all).is_some_and(|found| found.pid == server.pid))
        .map(served_json)
        .collect();
    json!({
        "pid": server.pid,
        "name": server.name,
        "folder": server.folder,
        "spawn": server.spawn,
        "sessions": server.sessions,
        "page": server.environment_url,
        "attention": server.attention.as_ref().map(|attention| &attention.text),
        "window": server.window.as_ref().map(|window| &window.window_id),
        "claudeVersion": server.claude_version,
        "updatePending": server.update_pending.then_some(true),
        "installedVersion": server.installed_version,
        "served": (!served.is_empty()).then_some(served),
    })
}

/// Pure: the server `reference` names: its pid, its name, or its folder.
fn pick_server<'a>(reference: &str, servers: &'a [RcServer]) -> Result<&'a RcServer, String> {
    let wanted = reference.trim();
    let found: Vec<&RcServer> = servers
        .iter()
        .filter(|server| {
            server.pid.to_string() == wanted
                || server
                    .name
                    .as_deref()
                    .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
                || server.folder.trim_end_matches('/') == wanted.trim_end_matches('/')
        })
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] if servers.is_empty() => Err("It has no Remote Control servers.".to_owned()),
        [] => Err(format!(
            "No server called {wanted:?}. There are: {}.",
            servers
                .iter()
                .map(|server| format!(
                    "{} ({}, pid {})",
                    server.name.as_deref().unwrap_or("unnamed"),
                    server.folder,
                    server.pid
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        _ => Err(format!(
            "More than one server is called {wanted:?}: name it by its pid."
        )),
    }
}

/// The profile's servers, on this Mac or on its host.
async fn servers_of(target: &Target) -> Result<Vec<RcServer>, String> {
    match target {
        Target::Local { id, .. } => {
            let id = id.clone();
            blocking(move || Ok(local_rc::list(&id))).await
        }
        Target::Remote {
            host_id, account, ..
        } => remote::rc_servers(&host_list()?, secrets::store(), host_id, account)
            .await
            .map_err(why),
    }
}

/// The tmux window a server runs in, as `@N`.
fn window_of(server: &RcServer) -> Result<String, String> {
    server
        .window
        .as_ref()
        .map(|window| window.window_id.clone())
        .ok_or_else(|| {
            format!(
                "{} was started outside this app's tmux, so its window can't be reached.",
                server.name.as_deref().unwrap_or(&server.folder)
            )
        })
}

async fn list_rc_servers(reference: &str) -> Outcome {
    let target = target(reference).await?;
    let servers = servers_of(&target).await?;
    let sessions = match &target {
        Target::Remote {
            host_id, account, ..
        } => remote_sessions(host_id, account).await?,
        Target::Local { .. } => Vec::new(),
    };
    Ok(Value::Array(
        servers
            .iter()
            .map(|server| server_json(server, &sessions, &servers))
            .collect(),
    ))
}

async fn start_rc_server(params: StartServerParams) -> Outcome {
    let request = StartRcServerRequest {
        folder: params.folder,
        name: params.name.filter(|name| !name.trim().is_empty()),
        spawn: params.worktree.then(|| "worktree".to_owned()),
        trust_folder: params.trust_folder.unwrap_or(true),
    };
    let started = match target(&params.profile).await? {
        Target::Local { id, .. } => blocking(move || local_rc::start(&id, &request)).await?,
        Target::Remote {
            host_id, account, ..
        } => remote::start_rc_server(
            &host_list()?,
            secrets::store(),
            &host_id,
            &account,
            &request,
        )
        .await
        .map_err(why)?,
    };
    Ok(json!({
        "server": server_json(&started.server, &[], &[]),
        "alreadyRunning": started.already_running,
    }))
}

async fn stop_rc_server(reference: &str, server: &str) -> Outcome {
    let target = target(reference).await?;
    let servers = servers_of(&target).await?;
    let found = pick_server(server, &servers)?;
    window_of(found)?;
    let pid = found.pid;
    let stopped = match target {
        Target::Local { id, .. } => blocking(move || local_rc::stop(&id, pid)).await?,
        Target::Remote {
            host_id, account, ..
        } => {
            remote::stop_rc_server(&host_list()?, secrets::store(), &host_id, &account, pid)
                .await
                .map_err(why)?
                .was_running
        }
    };
    Ok(json!({ "stopped": stopped, "pid": pid }))
}

async fn read_window(reference: &str, server: &str) -> Outcome {
    let target = target(reference).await?;
    let window = window_of(pick_server(server, &servers_of(&target).await?)?)?;
    let screen = match target {
        Target::Local { .. } => {
            let id = window.clone();
            blocking(move || local_rc::window_screen(&id)).await?
        }
        Target::Remote {
            host_id, account, ..
        } => remote::window_screen(&host_list()?, secrets::store(), &host_id, &account, &window)
            .await
            .map_err(why)?,
    };
    Ok(json!({ "window": window, "screen": screen.text }))
}

async fn send_to_window(params: SendKeysParams) -> Outcome {
    if params.keys.is_empty() {
        return Err("Say what to send: keys, text, or both.".to_owned());
    }
    let target = target(&params.profile).await?;
    let window = window_of(pick_server(&params.server, &servers_of(&target).await?)?)?;
    let keys: Vec<WindowKey> = params
        .keys
        .into_iter()
        .map(|key| match key {
            KeyParam::Key { key } => WindowKey::Key(key),
            KeyParam::Text { text } => WindowKey::Text(text),
        })
        .collect();
    let screen = match target {
        Target::Local { .. } => {
            let id = window.clone();
            blocking(move || local_rc::window_keys(&id, &keys)).await?
        }
        Target::Remote {
            host_id, account, ..
        } => remote::window_keys(
            &host_list()?,
            secrets::store(),
            &host_id,
            &account,
            &window,
            keys,
        )
        .await
        .map_err(why)?,
    };
    Ok(json!({ "window": window, "screen": screen.text }))
}

async fn open_session_in_claude(reference: &str, session: &str) -> Outcome {
    let (host_id, _, account) = remote_target(reference).await?;
    let found = remote_session(&host_id, &account, session).await?;
    let bridge = found.bridge_session_id.clone().ok_or_else(|| {
        format!(
            "{} has no Remote Control conversation: it isn't running, or it hasn't connected yet.",
            found.title.as_deref().unwrap_or(&found.id)
        )
    })?;
    let email = remote::accounts(&host_list()?, secrets::store(), &host_id)
        .await
        .map_err(why)?
        .into_iter()
        .find(|candidate| candidate.name == account)
        .and_then(|candidate| candidate.account)
        .and_then(|signed_in| signed_in.email);
    let (_, web) = open_in_claude::links(&bridge).map_err(why)?;
    let opened = blocking(move || {
        open_in_claude::open_in_claude(email.as_deref(), &bridge, env!("CARGO_PKG_VERSION"), None)
    })
    .await?;
    Ok(
        json!({ "openedIn": opened.app.unwrap_or_else(|| "claude.ai".to_owned()), "note": opened.note, "link": web }),
    )
}

async fn open_profile(reference: &str) -> Outcome {
    let Target::Local { id, name } = target(reference).await? else {
        return Err(
            "An account on a host has no desktop app: open_in_claude opens one of its sessions."
                .to_owned(),
        );
    };
    let opened_id = id.clone();
    blocking(move || match AppKind::from_default_id(&opened_id) {
        Some(kind) => {
            let install = crate::commands::detect_existing_install(kind)?;
            let data_dir = install.gui_path.ok_or_else(|| {
                AppError::Validation("the stock install has no desktop app".into())
            })?;
            let app_spec = kind.spec();
            crate::launch::focus_or_launch(&data_dir, app_spec, crate::launch::focus_pid, || {
                crate::launch::open_new_instance(&data_dir, app_spec, None)?;
                crate::launch::wait_for_new_instance(&data_dir, app_spec);
                Ok(())
            })
        }
        None => crate::cli::open_profile(&opened_id).map_err(AppError::Validation),
    })
    .await?;
    Ok(json!({ "opened": name }))
}

async fn switch_account(reference: &str) -> Outcome {
    let (host_id, host_label, account) = remote_target(reference).await?;
    let list = host_list()?;
    let before = remote::accounts(&list, secrets::store(), &host_id)
        .await
        .map_err(why)?
        .into_iter()
        .find(|found| found.name == account)
        .ok_or_else(|| format!("{host_label} has no profile called {account}."))?;
    let signed_out = remote::logout(&list, secrets::store(), &host_id, &account, true, true)
        .await
        .map_err(why)?;
    let started = remote::start_login(&list, secrets::store(), &host_id, &account, true)
        .await
        .map_err(why)?;
    Ok(json!({
        "profile": format!("{host_label}/{account}"),
        "wasSignedInAs": before.account.as_ref().and_then(|signed| signed.email.clone()),
        "stoppedSessions": signed_out.stopped_ids,
        "signIn": {
            "loginId": started.login_id,
            "url": started.url,
            "expiresAt": started.expires_at,
        },
        "next": "The sign-in page is open in this Mac's browser. Sign in there as the account to switch to (if claude.ai shows the old one, switch it first), then call finish_sign_in with the code the page shows.",
    }))
}

async fn finish_sign_in(params: FinishSignInParams) -> Outcome {
    let (host_id, host_label, account) = remote_target(&params.profile).await?;
    let signed = remote::submit_login(
        &host_list()?,
        secrets::store(),
        &host_id,
        &params.login_id,
        &params.code,
    )
    .await
    .map_err(why)?;
    Ok(json!({
        "profile": format!("{host_label}/{account}"),
        "signedInAs": signed.account.as_ref().and_then(|signed| signed.email.clone()),
        "plan": signed.account.as_ref().and_then(|signed| signed.plan.clone()),
        "resumingSessions": signed.pending_resume,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(pid: i32, folder: &str, name: Option<&str>) -> RcServer {
        serde_json::from_value(json!({
            "pid": pid,
            "folder": folder,
            "name": name,
            "spawn": "same-dir",
            "sessions": 1,
            "window": { "session": "ai", "windowId": format!("@{pid}"), "paneId": "%1" },
            "environmentUrl": null,
            "attention": null,
        }))
        .unwrap()
    }

    fn session(id: &str, cwd: &str, served: bool) -> RemoteSession {
        serde_json::from_value(json!({
            "id": id,
            "cwd": cwd,
            "title": "Brain",
            "named": true,
            "lastPrompt": null,
            "updatedAt": "2026-09-23T10:00:00Z",
            "sizeBytes": 10,
            "running": true,
            "window": null,
            "remoteControl": true,
            "bridgeSessionId": "session_01ABC",
            "served": served,
        }))
        .unwrap()
    }

    #[test]
    fn keys_read_as_claude_writes_them() {
        let keys: Vec<KeyParam> = serde_json::from_value(
            json!([{ "key": "Down" }, { "text": "yes" }, { "key": "Enter" }]),
        )
        .unwrap();
        assert!(matches!(&keys[0], KeyParam::Key { key } if key == "Down"));
        assert!(matches!(&keys[1], KeyParam::Text { text } if text == "yes"));
    }

    #[test]
    fn nulls_are_left_out_all_the_way_down() {
        assert_eq!(
            without_nulls(json!({ "a": null, "b": [{ "c": null, "d": 1 }], "e": false })),
            json!({ "b": [{ "d": 1 }], "e": false })
        );
    }

    #[test]
    fn a_server_lists_the_sessions_it_serves_the_deepest_folder_winning() {
        let servers = [
            server(1, "/home/marcus", None),
            server(2, "/home/marcus/brain", Some("Brain")),
        ];
        let sessions = [
            session("a", "/home/marcus/brain/.claude/worktrees/x", true),
            session("b", "/home/marcus/brainy", true),
            // Started from the CLI: no server's.
            session("c", "/home/marcus/brain", false),
        ];
        let outer = without_nulls(server_json(&servers[0], &sessions, &servers));
        let inner = without_nulls(server_json(&servers[1], &sessions, &servers));
        assert_eq!(outer["served"][0]["id"], "b", "{outer}");
        assert_eq!(outer["served"].as_array().map(Vec::len), Some(1));
        assert_eq!(inner["served"][0]["id"], "a", "{inner}");
        assert_eq!(
            inner["served"][0]["link"],
            "https://claude.ai/code/session_01ABC"
        );
        assert_eq!(inner["window"], "@2");
    }

    #[test]
    fn a_server_by_its_pid_name_or_folder() {
        let servers = [
            server(1, "/home/marcus/www", Some("vb4")),
            server(2, "/home/marcus/brain", Some("Brain")),
        ];
        assert_eq!(pick_server("2", &servers).unwrap().pid, 2);
        assert_eq!(pick_server("vb4", &servers).unwrap().pid, 1);
        assert_eq!(pick_server("/home/marcus/brain/", &servers).unwrap().pid, 2);
        let error = pick_server("nope", &servers).unwrap_err();
        assert!(error.contains("vb4 (/home/marcus/www, pid 1)"), "{error}");
        assert!(pick_server("x", &[])
            .unwrap_err()
            .contains("no Remote Control servers"));
    }

    /// Against a real server on loopback, paired through the app's own code
    /// and its own host list as the app would have it.
    #[tokio::test(flavor = "multi_thread")]
    #[expect(
        clippy::await_holding_lock,
        reason = "the lock keeps other tests from emptying the data dir for the whole test"
    )]
    async fn works_a_host_by_its_name() {
        // The app's data dir is shared, and other tests empty it.
        let _serial = crate::test_support::APP_DIR_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        crate::paths::ensure_app_dir().unwrap();
        let server = crate::remote::tests::start_server().await;
        let list = HostList::default_list().unwrap();
        remote::pair(
            &list,
            secrets::store(),
            &server.code("mcp"),
            Some("mcp-host".into()),
        )
        .await
        .unwrap();

        let profiles = list_profiles().await.unwrap();
        let shown = profiles["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|found| found["host"] == "mcp-host")
            .expect("the host is listed")
            .clone();
        assert_eq!(shown["online"], true, "{shown}");
        assert_eq!(shown["accounts"][0]["profile"], "mcp-host/work", "{shown}");

        let error = read_window("MCP-HOST/work", "nope").await.unwrap_err();
        assert!(error.contains("no Remote Control servers"), "{error}");
        let error = open_profile("mcp-host/work").await.unwrap_err();
        assert!(error.contains("no desktop app"), "{error}");
    }
}

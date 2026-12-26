//! Delta Chat over email: setup, the chat list, a chat view and a composer.
//! The Delta Chat core runs as `deltachat-rpc-server` beside the app and is
//! joined to the SDK's one poll loop through its pipes.

use crate::emojis::EMOJIS;
use crate::rpc::{self, Core, Reply};
use gh0st_app::codes;
use gh0st_app::prelude::*;
use gh0st_app::{Pick, PickSpec, Post};
use gh0st_core::json::Value;
use gh0st_core::rt;
use gh0st_ui::color::{Color, hex, mix, parse_hex, rgb};
use gh0st_ui::icon::{self, IconSize};
use gh0st_ui::image::Image;
use gh0st_ui::text::fold;
use gh0st_ui::widgets;
use gh0st_ui::{Rect, Theme};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const APP_ICON: &str = "message-circle";
const SELF_ID: u32 = 1;
const MAX_CHATS: usize = 200;
const MAX_MESSAGES: usize = 100;
const AVATAR_SIZE: u32 = 24;
const AVATAR_LARGE_SIZE: u32 = 80;

const D_NEW_CHAT: u32 = 100;
const D_NEW_GROUP: u32 = 101;
const D_ADD_MEMBER: u32 = 102;
const D_INVITE: u32 = 103;
const D_DELETE: u32 = 104;
const D_PROFILE_NAME: u32 = 106;
const D_PROFILE_REMOVE_PHOTO: u32 = 107;
const D_ACCOUNT_LOGOUT: u32 = 108;

const NEW_CHAT: u32 = 10;
const NEW_GROUP: u32 = 11;
const MARK_ALL: u32 = 12;
const RELOAD: u32 = 13;
const ACCOUNT: u32 = 14;
const MY_INVITE: u32 = 15;
const PROFILE: u32 = 16;
const AUTOSTART: u32 = 17;
const AUTOSTART_KEY: &str = "gh0st.app.cpz_delta_chat_desktop.autostart";
const SEND_FILE: u32 = 24;
const SAVE_FILE: u32 = 25;
const OPEN_FILES: u32 = 26;
const FILES_DELETE: u32 = 27;
const SEND_EMOJI: u32 = 28;
const EMOJI_FIND: u32 = 29;
const REACT: u32 = 30;
const SCROLL_UP: u32 = 31;
const SCROLL_DOWN: u32 = 32;
const SCROLL_PAGE_UP: u32 = 33;
const SCROLL_PAGE_DOWN: u32 = 34;
const SCROLL_TOP: u32 = 35;
const SCROLL_BOTTOM: u32 = 36;
const EMOJI_UP: u32 = 37;
const EMOJI_DOWN: u32 = 38;
const EMOJI_LEFT: u32 = 39;
const EMOJI_RIGHT: u32 = 40;
const EMOJI_PAGE_UP: u32 = 41;
const EMOJI_PAGE_DOWN: u32 = 42;
const EMOJI_TOP: u32 = 43;
const EMOJI_BOTTOM: u32 = 44;
const CHAT_PROFILE: u32 = 45;
const COPY_MESSAGE: u32 = 46;
const COPY_INVITE: u32 = 47;

const D_FILE_DELETE: u32 = 105;

/// An outgoing attachment still pending while the account is online after this
/// long is treated as delivered. The core sends in order and retries the head,
/// so one rejecting relay holds every later message even when the recipient
/// already got the file.
const STUCK_SEND_SECS: i64 = 15;
const TEMP_ID_BASE: u32 = 0xffff_0000;
const EMOJI_COLS: usize = 7;
const EMOJI_ROWS: usize = 3;

const WRITE: u32 = 20;
const ADD_MEMBER: u32 = 21;
const MARK_READ: u32 = 22;
const LEAVE_OR_DELETE: u32 = 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Starting,
    Setup,
    Email,
    Chats,
    Chat,
    ChatInfo,
    Copy,
    Files,
    Invite,
    Profile,
    Emoji,
    Accounts,
}

#[derive(Debug)]
enum Ask {
    Ignore,
    Accounts,
    StartAccount(Vec<u32>),
    AccountsList,
    AccountAddr(u32),
    AddedAccount,
    SwitchAccount(u32),
    AccountRemoved,
    AccountsAfterLogout,
    CancelAccount(u32),
    IncomingNotice { chat: u32 },
    AddAccount,
    CheckConfigured(u32),
    InitTransports(u32),
    AddTransport(u32),
    Transports,
    Connectivity,
    ChatIds,
    ChatItems(Vec<u32>),
    MessageIds(u32),
    Messages { chat: u32, ids: Vec<u32> },
    Sent { chat: u32, text: String },
    NewContact,
    NewChat,
    CheckQr(String),
    Joined,
    CreatedGroup,
    AddMemberContact { chat: u32 },
    AddedMember,
    MarkAll,
    Deleted,
    Invite,
    FileSent { chat: u32, name: String, temp: u32 },
    FileSaved { name: String },
    DownloadRequested { name: String, msg: u32 },
    OpenFileReady { path: PathBuf },
    FileDeleted { chat: u32, name: String },
    StuckCancelled { chat: u32, name: String },
    ProfileName,
    ProfileAvatar,
    SavedProfile { message: &'static str },
    Reacted { removed: bool },
    GhostReactions { chat: u32, msg_id: u32 },
    ChatContact { chat: u32 },
    ChatContacts { chat: u32 },
}

#[derive(Clone)]
struct ChatItem {
    id: u32,
    name: String,
    summary: String,
    fresh: u32,
    is_group: bool,
    is_request: bool,
    letter: char,
    color: Color,
    avatar: Option<Rc<Image>>,
    avatar_path: String,
    dm_contact: Option<u32>,
}

#[derive(Clone)]
struct AccountEntry {
    id: u32,
    addr: String,
    name: String,
    configured: bool,
}

#[derive(Clone)]
struct Reaction {
    emoji: String,
    count: u32,
    from_self: bool,
}

#[derive(Clone)]
struct Message {
    id: u32,
    text: String,
    timestamp: i64,
    is_info: bool,
    error: Option<String>,
    view_type: String,
    file_name: Option<String>,
    file_path: Option<String>,
    local_path: Option<String>,
    file_bytes: u64,
    download_state: String,
    state: u32,
    sender: String,
    reactions: Vec<Reaction>,
}

#[derive(Clone)]
struct Ghost {
    chat: u32,
    msg: Message,
}

impl Message {
    fn is_attachment(&self) -> bool {
        !self.is_info
            && matches!(
                self.view_type.as_str(),
                "Image" | "Gif" | "Sticker" | "Audio" | "Voice" | "Video" | "File"
            )
    }
}

#[derive(Clone)]
struct FileEntry {
    msg_id: u32,
    name: String,
    view_type: String,
    download_state: String,
    note: String,
}

#[derive(Clone)]
struct CopyEntry {
    text: String,
    label: String,
    note: String,
    icon: &'static str,
}

struct PendingSave {
    chat: u32,
    msg_id: u32,
    name: String,
    path: PathBuf,
}

struct PendingOpen {
    chat: u32,
    msg_id: u32,
    name: String,
}

struct ChatView {
    id: u32,
    name: String,
    is_group: bool,
    dm_contact: Option<u32>,
    avatar_path: String,
    letter: char,
    color: Color,
    messages: Vec<Message>,
    loading: bool,
    scroll_y: Cell<i32>,
    max_scroll: Cell<i32>,
    viewport_h: Cell<i32>,
    step: Cell<i32>,
    stick_bottom: Cell<bool>,
}

impl ChatView {
    fn new(id: u32, name: String, is_group: bool) -> ChatView {
        ChatView {
            id,
            name: name.clone(),
            is_group,
            dm_contact: None,
            avatar_path: String::new(),
            letter: chat_letter(&name),
            color: chat_color(id, &name, ""),
            messages: Vec::new(),
            loading: true,
            scroll_y: Cell::new(0),
            max_scroll: Cell::new(0),
            viewport_h: Cell::new(0),
            step: Cell::new(20),
            stick_bottom: Cell::new(true),
        }
    }
}

struct ChatInfoView {
    chat: u32,
    name: String,
    is_group: bool,
    letter: char,
    color: Color,
    avatar: Option<Rc<Image>>,
    address: String,
    status: String,
    details: String,
    loading: bool,
    error: Option<String>,
}

pub struct DeltaChat {
    server_override: Option<PathBuf>,
    core: Option<Core>,
    pending: BTreeMap<u64, Ask>,
    notified: BTreeMap<u32, u32>,
    account: Option<u32>,
    pending_account: Option<u32>,
    accounts: Vec<AccountEntry>,
    accounts_list: List,
    configured: bool,
    autostart: bool,
    in_front: bool,
    self_addr: String,
    connectivity: u32,
    screen: Screen,
    setup_list: List,
    setup_form: Form,
    configuring: bool,
    config_error: Option<String>,
    chats: Vec<ChatItem>,
    chats_loaded: bool,
    chat_list: List,
    avatars: BTreeMap<String, Option<Rc<Image>>>,
    chat: Option<ChatView>,
    chat_info: Option<ChatInfoView>,
    composing: bool,
    composer: TextField,
    refresh_timer: Option<Timer>,
    event_timer: Option<Timer>,
    pending_invite: Option<String>,
    pending_open_chat: Option<u32>,
    invite: String,
    invite_loading: bool,
    send_pick: Option<Pick>,
    save_pick: Option<(Pick, u32, String)>,
    avatar_pick: Option<Pick>,
    profile_name: String,
    profile_avatar: String,
    profile_list: List,
    emoji_at: usize,
    emoji_top: usize,
    emoji_search: Search,
    emoji_was_composing: bool,
    reaction_msg: Option<u32>,
    next_temp: u32,
    files: Vec<FileEntry>,
    files_list: List,
    copy_items: Vec<CopyEntry>,
    copy_list: List,
    pending_save: Option<PendingSave>,
    pending_open: Option<PendingOpen>,
    pending_delete_file: Option<(u32, u32, u32, String)>,
    ghosts: Vec<Ghost>,
    cache: Option<PathBuf>,
    unblock_timer: Option<Timer>,
    server_error: Option<String>,
}

impl Default for DeltaChat {
    fn default() -> Self {
        Self::new()
    }
}

impl DeltaChat {
    pub fn new() -> DeltaChat {
        DeltaChat::with_server_override(None)
    }

    pub fn with_server(server: PathBuf) -> DeltaChat {
        DeltaChat::with_server_override(Some(server))
    }

    fn with_server_override(server_override: Option<PathBuf>) -> DeltaChat {
        let mut setup_list = List::stopping();
        setup_list.set_len(2);
        let mut profile_list = List::stopping();
        profile_list.set_len(3);
        let accounts_list = List::stopping();
        DeltaChat {
            server_override,
            core: None,
            pending: BTreeMap::new(),
            notified: BTreeMap::new(),
            account: None,
            pending_account: None,
            accounts: Vec::new(),
            accounts_list,
            configured: false,
            autostart: true,
            in_front: true,
            self_addr: String::new(),
            connectivity: 0,
            screen: Screen::Starting,
            setup_list,
            setup_form: Form::new().text("Email address").password("Password"),
            configuring: false,
            config_error: None,
            chats: Vec::new(),
            chats_loaded: false,
            chat_list: List::stopping(),
            avatars: BTreeMap::new(),
            chat: None,
            chat_info: None,
            composing: false,
            composer: TextField::new(),
            refresh_timer: None,
            event_timer: None,
            pending_invite: None,
            pending_open_chat: None,
            invite: String::new(),
            invite_loading: false,
            send_pick: None,
            save_pick: None,
            avatar_pick: None,
            profile_name: String::new(),
            profile_avatar: String::new(),
            profile_list,
            emoji_at: 0,
            emoji_top: 0,
            emoji_search: Search::new(),
            emoji_was_composing: false,
            reaction_msg: None,
            next_temp: u32::MAX,
            files: Vec::new(),
            files_list: List::stopping(),
            copy_items: Vec::new(),
            copy_list: List::stopping(),
            pending_save: None,
            pending_open: None,
            pending_delete_file: None,
            ghosts: Vec::new(),
            cache: None,
            unblock_timer: None,
            server_error: None,
        }
    }

    fn start_core(&mut self, cx: &mut Cx) {
        self.autostart = cx.settings().get_bool(AUTOSTART_KEY).unwrap_or(true);
        let server = self
            .server_override
            .clone()
            .unwrap_or_else(rpc::server_path);
        let raw = cx.data_dir();
        let data = raw
            .parent()
            .map_or_else(|| raw.clone(), |p| p.join("gh0st-cpz-delta-chat"));
        let _ = std::fs::remove_dir(&raw);
        let _ = std::fs::create_dir_all(&data);
        let _ = std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o700));
        let accounts = data.join("accounts");
        self.cache = cache_dir(cx);
        match Core::spawn(cx, &server, &accounts) {
            Ok(mut core) => {
                core.request_event(cx);
                self.core = Some(core);
                self.server_error = None;
                self.pending.clear();
                self.screen = Screen::Starting;
                self.ask(cx, "get_all_account_ids", "", Ask::Accounts);
            }
            Err(e) => {
                self.server_error = Some(format!("Couldn't start Delta Chat: {e}"));
                self.screen = Screen::Starting;
            }
        }
    }

    fn ask(&mut self, cx: &mut Cx, method: &str, params: &str, ask: Ask) {
        let Some(core) = self.core.as_mut() else {
            return;
        };
        let Some(id) = core.request(cx, method, params) else {
            return;
        };
        if !matches!(ask, Ask::Ignore) {
            self.pending.insert(id, ask);
        }
    }

    fn next_event(&mut self, cx: &mut Cx) {
        if let Some(core) = self.core.as_mut() {
            core.request_event(cx);
        }
    }

    fn account_or_warn(&mut self, cx: &mut Cx) -> Option<u32> {
        if let Some(a) = self.account {
            return Some(a);
        }
        cx.toast_tone(Tone::Warning, "No account yet");
        None
    }

    fn finish_setup(&mut self, account: u32, cx: &mut Cx) {
        self.clear_all_notices(cx);
        if self.account.is_some() && self.account != Some(account) {
            self.save_ghosts();
        }
        self.account = Some(account);
        self.pending_account = None;
        self.configured = true;
        self.configuring = false;
        self.config_error = None;
        self.self_addr.clear();
        self.connectivity = 0;
        self.chats.clear();
        self.chats_loaded = false;
        self.chat_list.set_len(0);
        self.chat_list.select(0);
        self.chat = None;
        self.composing = false;
        self.composer.take();
        self.files.clear();
        self.files_list.set_len(0);
        self.copy_items.clear();
        self.copy_list.set_len(0);
        self.ghosts.clear();
        self.load_ghosts();
        self.screen = Screen::Starting;
        let p = account.to_string();
        self.ask(cx, "list_transports", &p, Ask::Transports);
        self.ask(cx, "start_io", &p, Ask::Ignore);
        self.ask(cx, "get_connectivity", &p, Ask::Connectivity);
        self.load_profile(cx);
        self.reload_chats(cx);
    }

    fn setup_account(&self) -> Option<u32> {
        self.pending_account.or(self.account)
    }

    fn open_accounts(&mut self, cx: &mut Cx) {
        self.screen = Screen::Accounts;
        self.accounts_list.select(0);
        self.reload_accounts(cx);
    }

    fn reload_accounts(&mut self, cx: &mut Cx) {
        self.ask(cx, "get_all_accounts", "", Ask::AccountsList);
    }

    fn sync_accounts_list(&mut self) {
        self.accounts_list.set_len(self.accounts.len() + 2);
    }

    fn switch_account(&mut self, id: u32, cx: &mut Cx) {
        if self.account == Some(id) {
            return;
        }
        if let Some(old) = self.account {
            self.ask(cx, "stop_io", &old.to_string(), Ask::Ignore);
        }
        self.ask(
            cx,
            "select_account",
            &id.to_string(),
            Ask::SwitchAccount(id),
        );
    }

    fn state_name(&self) -> &'static str {
        match self.connectivity {
            4000 => "Connected",
            3000 => "Getting messages",
            2000 => "Connecting",
            1000 => "Offline",
            _ => "Not checked",
        }
    }

    fn clear_chat_notice(&mut self, chat: u32, cx: &mut Cx) {
        self.notified.remove(&chat);
        cx.unpost(&format!("chat-{chat}"));
    }

    fn clear_all_notices(&mut self, cx: &mut Cx) {
        for chat in self.notified.keys().copied().collect::<Vec<_>>() {
            cx.unpost(&format!("chat-{chat}"));
        }
        self.notified.clear();
    }

    fn post_chat_notice(&mut self, chat: u32, title: &str, body: &str, cx: &mut Cx) {
        let title = if title.trim().is_empty() {
            self.chats
                .iter()
                .find(|c| c.id == chat)
                .map_or("Delta Chat", |c| c.name.as_str())
                .to_string()
        } else {
            one_line(title, 60)
        };
        let body = one_line(body, 100);
        let count = *self.notified.get(&chat).unwrap_or(&1);
        cx.post_with(
            &format!("chat-{chat}"),
            &title,
            &body,
            Post {
                count,
                ..Post::default()
            },
        );
    }

    fn load_profile(&mut self, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let a = account.to_string();
        self.ask(
            cx,
            "get_config",
            &format!("{a},\"displayname\""),
            Ask::ProfileName,
        );
        self.ask(
            cx,
            "get_config",
            &format!("{a},\"selfavatar\""),
            Ask::ProfileAvatar,
        );
    }

    fn load_avatar(&mut self, path: &str) -> Option<Rc<Image>> {
        if path.is_empty() {
            return None;
        }
        if let Some(cached) = self.avatars.get(path) {
            return cached.clone();
        }
        let image = decode_avatar(Path::new(path), AVATAR_SIZE)
            .ok()
            .map(Rc::new);
        self.avatars.insert(path.to_string(), image.clone());
        image
    }

    fn reload_chats(&mut self, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let params = format!("{account},null,null,null");
        self.ask(cx, "get_chatlist_entries", &params, Ask::ChatIds);
    }

    fn refresh_messages(&mut self, chat: u32, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let params = format!("{account},{chat},false,false");
        self.ask(cx, "get_message_ids", &params, Ask::MessageIds(chat));
    }

    fn schedule_refresh(&mut self, cx: &mut Cx) {
        if self.refresh_timer.is_none() {
            self.refresh_timer = Some(cx.after(120));
        }
    }

    fn refresh_now(&mut self, cx: &mut Cx) {
        self.reload_chats(cx);
        if let Some(chat) = self.chat.as_ref() {
            let id = chat.id;
            self.refresh_messages(id, cx);
        }
    }

    fn open_chat(&mut self, item: &ChatItem, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        self.clear_chat_notice(item.id, cx);
        self.clear_pending_files();
        self.files.clear();
        self.files_list.set_len(0);
        self.copy_items.clear();
        self.copy_list.set_len(0);
        let mut view = ChatView::new(item.id, item.name.clone(), item.is_group);
        view.dm_contact = item.dm_contact;
        view.avatar_path = item.avatar_path.clone();
        view.letter = item.letter;
        view.color = item.color;
        self.chat = Some(view);
        self.chat_info = None;
        self.screen = Screen::Chat;
        self.composing = false;
        self.reaction_msg = None;
        self.composer.take();
        self.ask(
            cx,
            "marknoticed_chat",
            &format!("{account},{}", item.id),
            Ask::Ignore,
        );
        self.refresh_messages(item.id, cx);
    }

    fn open_chat_profile(&mut self, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let Some(chat) = self.chat.as_ref() else {
            return;
        };
        let chat_id = chat.id;
        let dm_contact = chat.dm_contact;
        let avatar = if chat.avatar_path.is_empty() {
            None
        } else {
            decode_avatar(Path::new(&chat.avatar_path), AVATAR_LARGE_SIZE)
                .ok()
                .map(Rc::new)
        };
        let info = ChatInfoView {
            chat: chat_id,
            name: chat.name.clone(),
            is_group: chat.is_group,
            letter: chat.letter,
            color: chat.color,
            avatar,
            address: String::new(),
            status: String::new(),
            details: String::new(),
            loading: true,
            error: None,
        };
        self.chat_info = Some(info);
        self.screen = Screen::ChatInfo;
        if let Some(contact) = dm_contact {
            self.ask(
                cx,
                "get_contact",
                &format!("{account},{contact}"),
                Ask::ChatContact { chat: chat_id },
            );
        } else {
            self.ask(
                cx,
                "get_chat_contacts",
                &format!("{account},{chat_id}"),
                Ask::ChatContacts { chat: chat_id },
            );
        }
    }

    fn start_composing(&mut self) {
        self.composing = true;
        self.composer.set("");
    }

    fn ghost_file(&self) -> Option<PathBuf> {
        let account = self.account?;
        Some(self.cache.as_ref()?.join(format!("ghosts-{account}.tsv")))
    }

    fn load_ghosts(&mut self) {
        let Some(path) = self.ghost_file() else {
            return;
        };
        let text = std::fs::read_to_string(&path).ok().or_else(|| {
            (self.account == Some(1))
                .then(|| {
                    self.cache
                        .as_ref()
                        .and_then(|c| std::fs::read_to_string(c.join("ghosts.tsv")).ok())
                })
                .flatten()
        });
        let Some(text) = text else {
            return;
        };
        let mut out = Vec::new();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 8 {
                continue;
            }
            let (Some(chat), Some(id), Some(ts), Some(bytes)) = (
                f[0].parse::<u32>().ok(),
                f[1].parse::<u32>().ok(),
                f[2].parse::<i64>().ok(),
                f[4].parse::<u64>().ok(),
            ) else {
                continue;
            };
            let local = pct_decode(f[7]);
            let local = (!local.is_empty() && Path::new(&local).is_file()).then_some(local);
            out.push(Ghost {
                chat,
                msg: Message {
                    id,
                    text: pct_decode(f[6]),
                    timestamp: ts,
                    is_info: false,
                    error: None,
                    view_type: pct_decode(f[3]),
                    file_name: Some(pct_decode(f[5])),
                    file_path: None,
                    local_path: local,
                    file_bytes: bytes,
                    download_state: "Done".into(),
                    state: 26,
                    sender: "You".into(),
                    reactions: Vec::new(),
                },
            });
        }
        self.ghosts = out;
    }

    fn save_ghosts(&self) {
        let Some(path) = self.ghost_file() else {
            return;
        };
        let Some(cache) = self.cache.as_ref() else {
            return;
        };
        let _ = std::fs::create_dir_all(cache);
        let mut out = String::new();
        for g in &self.ghosts {
            let m = &g.msg;
            let local = m.local_path.as_deref().unwrap_or("");
            let name = m.file_name.as_deref().unwrap_or("");
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                g.chat,
                m.id,
                m.timestamp,
                pct_encode(&m.view_type),
                m.file_bytes,
                pct_encode(name),
                pct_encode(&m.text),
                pct_encode(local),
            ));
        }
        let tmp = path.with_extension("tsv.tmp");
        if std::fs::write(&tmp, out).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }

    fn inject_ghosts(&mut self, chat: u32) {
        let ghosts: Vec<Message> = self
            .ghosts
            .iter()
            .filter(|g| g.chat == chat)
            .map(|g| g.msg.clone())
            .collect();
        let Some(view) = self.chat.as_mut().filter(|c| c.id == chat) else {
            return;
        };
        for m in ghosts {
            if !view.messages.iter().any(|x| x.id == m.id) {
                view.messages.push(m);
            }
        }
        view.messages.sort_by_key(|m| (m.timestamp, m.id));
    }

    fn refresh_ghost_reactions(&mut self, chat: u32, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let ids: Vec<u32> = self
            .ghosts
            .iter()
            .filter(|g| g.chat == chat)
            .map(|g| g.msg.id)
            .collect();
        for msg_id in ids {
            self.ask(
                cx,
                "get_message_reactions",
                &format!("{account},{msg_id}"),
                Ask::GhostReactions { chat, msg_id },
            );
        }
    }

    fn set_ghost_reactions(&mut self, chat: u32, msg_id: u32, reactions: Vec<Reaction>) {
        if let Some(g) = self
            .ghosts
            .iter_mut()
            .find(|g| g.chat == chat && g.msg.id == msg_id)
        {
            g.msg.reactions = reactions.clone();
        }
        if let Some(view) = self.chat.as_mut().filter(|c| c.id == chat)
            && let Some(m) = view.messages.iter_mut().find(|m| m.id == msg_id)
        {
            m.reactions = reactions;
        }
    }

    fn copy_to_sent_cache(&self, m: &Message) -> Option<String> {
        let src = m.file_path.as_deref()?;
        let cache = self.cache.as_ref()?;
        let account = self.account.unwrap_or(0);
        let dir = cache.join("sent").join(format!("{account}-{}", m.id));
        std::fs::create_dir_all(&dir).ok()?;
        let dst = dir.join(safe_filename(&file_label(m)));
        if !dst.is_file() {
            std::fs::copy(src, &dst).ok()?;
        }
        dst.to_str().map(ToString::to_string)
    }

    fn is_online(&self) -> bool {
        matches!(self.connectivity, 3000 | 4000)
    }

    fn finalize_stuck_attachments(&mut self, cx: &mut Cx, announce: bool) {
        let connected = self.is_online();
        if !connected {
            return;
        }
        let Some(account) = self.account else {
            return;
        };
        let Some(view) = self.chat.as_ref() else {
            return;
        };
        let chat = view.id;
        let stuck: Vec<Message> = view
            .messages
            .iter()
            .filter(|m| is_stuck_attachment(m, connected))
            .cloned()
            .collect();
        if stuck.is_empty() {
            return;
        }
        let ids: Vec<u32> = stuck.iter().map(|m| m.id).collect();
        let mut last = String::new();
        for m in stuck {
            let name = file_label(&m);
            let mut g = m.clone();
            g.local_path = self.copy_to_sent_cache(&m);
            g.state = 26;
            g.error = None;
            g.sender = "You".into();
            let id = m.id;
            if let Some(existing) = self
                .ghosts
                .iter_mut()
                .find(|x| x.chat == chat && x.msg.id == id)
            {
                existing.msg = g;
            } else {
                self.ghosts.push(Ghost { chat, msg: g });
            }
            self.ask(
                cx,
                "delete_messages",
                &format!("{account},[{id}]"),
                Ask::StuckCancelled {
                    chat,
                    name: name.clone(),
                },
            );
            last = name;
        }
        if let Some(view) = self.chat.as_mut() {
            view.messages.retain(|m| !ids.contains(&m.id));
        }
        self.inject_ghosts(chat);
        self.sync_files();
        self.save_ghosts();
        if announce && !last.is_empty() {
            cx.toast(&format!("{last} sent"));
        }
    }

    fn arm_unblock_timer(&mut self, cx: &mut Cx) {
        if let Some(t) = self.unblock_timer.take() {
            cx.cancel(t);
        }
        if !self.is_online() {
            return;
        }
        let now = unix_now();
        let Some(view) = self.chat.as_ref() else {
            return;
        };
        let mut soonest: Option<u64> = None;
        for m in &view.messages {
            if m.sender == "You" && m.state == 20 && m.is_attachment() && m.timestamp > 0 {
                let age = now.saturating_sub(m.timestamp);
                let remain = (STUCK_SEND_SECS - age).max(0) as u64 * 1000;
                soonest = Some(soonest.map_or(remain, |s: u64| s.min(remain)));
            }
        }
        if let Some(ms) = soonest {
            self.unblock_timer = Some(cx.after(ms.max(100)));
        }
    }

    fn check_stuck_attachments(&mut self, cx: &mut Cx, announce: bool) {
        self.finalize_stuck_attachments(cx, announce);
        self.arm_unblock_timer(cx);
    }

    fn open_emoji_picker(&mut self) {
        if self.chat.is_none() {
            return;
        }
        self.reaction_msg = None;
        self.emoji_was_composing = self.composing;
        if !self.composing {
            self.start_composing();
        }
        self.emoji_at = 0;
        self.emoji_top = 0;
        self.emoji_search.cancel();
        self.screen = Screen::Emoji;
    }

    fn open_reaction_picker(&mut self, cx: &mut Cx) {
        let Some(chat_id) = self.chat.as_ref().map(|c| c.id) else {
            return;
        };
        let ghost_ids: Vec<u32> = self
            .ghosts
            .iter()
            .filter(|g| g.chat == chat_id)
            .map(|g| g.msg.id)
            .collect();
        let target = self.chat.as_ref().and_then(|c| {
            c.messages
                .iter()
                .rev()
                .find(|m| {
                    !m.is_info
                        && !is_temp_id(m.id)
                        && !ghost_ids.contains(&m.id)
                        && m.sender != "You"
                })
                .map(|m| m.id)
        });
        let Some(msg_id) = target else {
            cx.toast_tone(Tone::Warning, "No message from others");
            return;
        };
        self.reaction_msg = Some(msg_id);
        self.emoji_was_composing = false;
        self.emoji_at = 0;
        self.emoji_top = 0;
        self.emoji_search.cancel();
        self.screen = Screen::Emoji;
    }

    fn insert_emoji(&mut self, emoji: char, cx: &mut Cx) {
        if self.reaction_msg.is_some() {
            self.send_reaction(emoji, cx);
            return;
        }
        self.composer.key(Key::Char(emoji));
        self.composing = true;
        self.emoji_search.cancel();
        self.screen = Screen::Chat;
    }

    fn send_reaction(&mut self, emoji: char, cx: &mut Cx) {
        let Some(msg_id) = self.reaction_msg.take() else {
            return;
        };
        let Some(account) = self.account else {
            return;
        };
        let selected = emoji.to_string();
        let current = self
            .chat
            .as_ref()
            .and_then(|c| c.messages.iter().find(|m| m.id == msg_id))
            .and_then(|m| m.reactions.iter().find(|r| r.from_self))
            .map(|r| r.emoji.clone());
        let removed = current.as_deref() == Some(selected.as_str());
        let params = if removed {
            format!("{account},{msg_id},[]")
        } else {
            format!("{account},{msg_id},[{}]", q(&selected))
        };
        self.emoji_search.cancel();
        self.screen = Screen::Chat;
        self.ask(cx, "send_reaction", &params, Ask::Reacted { removed });
    }

    fn close_emoji_picker(&mut self) {
        if self.reaction_msg.take().is_some() {
            self.emoji_search.cancel();
            self.screen = Screen::Chat;
            return;
        }
        if !self.emoji_was_composing {
            self.composing = false;
            self.composer.take();
        }
        self.emoji_search.cancel();
        self.screen = Screen::Chat;
    }

    fn emoji_results(&self) -> Vec<usize> {
        if self.emoji_search.query().trim().is_empty() {
            return (0..EMOJIS.len()).collect();
        }
        self.emoji_search
            .rank(EMOJIS.len(), |i| self.emoji_search.score(&[EMOJIS[i].name]))
    }

    fn start_emoji_search(&mut self) {
        self.emoji_search.start();
        self.emoji_at = 0;
        self.emoji_top = 0;
    }

    fn move_emoji(&mut self, key: Key) {
        let results = self.emoji_results();
        let last = results.len().saturating_sub(1);
        let at = match key {
            Key::Up => self.emoji_at.saturating_sub(EMOJI_COLS),
            Key::Down => (self.emoji_at + EMOJI_COLS).min(last),
            Key::Left => self.emoji_at.saturating_sub(1),
            Key::Right => (self.emoji_at + 1).min(last),
            Key::Other(codes::PAGEUP) => self.emoji_at.saturating_sub(EMOJI_COLS * EMOJI_ROWS),
            Key::Other(codes::PAGEDOWN) => (self.emoji_at + EMOJI_COLS * EMOJI_ROWS).min(last),
            Key::Other(codes::HOME) => 0,
            Key::Other(codes::END) => last,
            _ => self.emoji_at,
        };
        self.emoji_at = at.min(last);
        let row = self.emoji_at / EMOJI_COLS;
        if row < self.emoji_top {
            self.emoji_top = row;
        } else if row >= self.emoji_top + EMOJI_ROWS {
            self.emoji_top = row + 1 - EMOJI_ROWS;
        }
        let max_top = results
            .len()
            .div_ceil(EMOJI_COLS)
            .saturating_sub(EMOJI_ROWS);
        self.emoji_top = self.emoji_top.min(max_top);
    }

    fn send_composer(&mut self, cx: &mut Cx) {
        let mut text = self.composer.take();
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            self.composing = false;
            return;
        }
        self.composing = false;
        let Some(account) = self.account else {
            return;
        };
        let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
            return;
        };
        self.check_stuck_attachments(cx, true);
        let params = format!("{account},{chat},{}", q(&trimmed));
        self.ask(
            cx,
            "misc_send_text_message",
            &params,
            Ask::Sent {
                chat,
                text: trimmed,
            },
        );
        text.clear();
    }

    fn pick_send_file(&mut self, cx: &mut Cx) {
        if self.chat.is_none() || self.account.is_none() {
            return;
        }
        let pick = cx.pick(PickSpec::open());
        self.send_pick = Some(pick);
    }

    fn sync_files(&mut self) {
        let connected = self.is_online();
        let fresh: Vec<FileEntry> = self
            .chat
            .as_ref()
            .map(|c| {
                c.messages
                    .iter()
                    .filter(|m| m.is_attachment())
                    .map(|m| {
                        let name = file_label(m);
                        FileEntry {
                            msg_id: m.id,
                            name,
                            view_type: m.view_type.clone(),
                            download_state: m.download_state.clone(),
                            note: file_note(m, connected),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let sel = self.files_list.selected();
        self.files = fresh;
        self.files_list.set_len(self.files.len());
        if self.files.is_empty() {
            self.files_list.select(0);
        } else if sel < self.files.len() {
            self.files_list.select(sel);
        }
    }

    fn open_files(&mut self) {
        if self.chat.is_none() {
            return;
        }
        self.sync_files();
        if !self.files.is_empty() {
            self.files_list.select(self.files.len() - 1);
        }
        self.screen = Screen::Files;
    }

    fn open_copy_picker(&mut self, cx: &mut Cx) {
        let Some(view) = self.chat.as_ref() else {
            return;
        };
        let items: Vec<CopyEntry> = view
            .messages
            .iter()
            .filter(|m| !m.is_info && !is_temp_id(m.id))
            .filter_map(|m| {
                let text = message_copy_text(m);
                if text.is_empty() {
                    return None;
                }
                let mut note = m.sender.clone();
                if m.timestamp > 0 {
                    let tm = rt::local_at(m.timestamp);
                    note.push_str(&format!("  {:02}:{:02}", tm.hour, tm.minute));
                }
                let icon = if m.is_attachment() {
                    attachment_icon(&m.view_type)
                } else {
                    "message-circle"
                };
                Some(CopyEntry {
                    label: one_line(&text, 80),
                    text,
                    note,
                    icon,
                })
            })
            .collect();
        if items.is_empty() {
            cx.toast_tone(Tone::Warning, "No messages to copy");
            return;
        }
        self.copy_items = items;
        self.copy_list.set_len(self.copy_items.len());
        self.copy_list.select(self.copy_items.len() - 1);
        self.screen = Screen::Copy;
    }

    fn copy_selected(&mut self, cx: &mut Cx) {
        let Some(item) = self.copy_items.get(self.copy_list.selected()).cloned() else {
            return;
        };
        let copied = cx.copy(item.text.as_bytes());
        self.screen = Screen::Chat;
        if copied {
            cx.toast("Message copied");
        } else {
            cx.toast_tone(Tone::Warning, "Couldn't copy message");
        }
    }

    fn copy_invite(&mut self, cx: &mut Cx) {
        if self.invite.is_empty() {
            cx.toast_tone(Tone::Warning, "No invite link");
            return;
        }
        if cx.copy(self.invite.as_bytes()) {
            cx.toast("Invite link copied");
        } else {
            cx.toast_tone(Tone::Warning, "Couldn't copy invite link");
        }
    }

    fn pick_save_file(&mut self, cx: &mut Cx) {
        let Some(entry) = self.files.get(self.files_list.selected()).cloned() else {
            cx.toast_tone(Tone::Warning, "No files in this chat");
            return;
        };
        let pick = cx.pick(PickSpec::save(&entry.name));
        self.save_pick = Some((pick, entry.msg_id, entry.name));
    }

    fn attachment_state(&self, chat: u32, msg_id: u32, name: &str) -> Option<(u32, String)> {
        let view = self.chat.as_ref().filter(|c| c.id == chat)?;
        if let Some(m) = view
            .messages
            .iter()
            .find(|m| m.id == msg_id && m.is_attachment())
        {
            return Some((m.id, m.download_state.clone()));
        }
        view.messages
            .iter()
            .rev()
            .find(|m| {
                m.is_attachment() && safe_filename(m.file_name.as_deref().unwrap_or("")) == name
            })
            .map(|m| (m.id, m.download_state.clone()))
    }

    fn open_file_entry(&mut self, entry: FileEntry, cx: &mut Cx) {
        let local = self
            .chat
            .as_ref()
            .and_then(|c| c.messages.iter().find(|m| m.id == entry.msg_id))
            .and_then(|m| m.local_path.clone());
        if let Some(path) = local {
            cx.open_file(Path::new(&path));
            return;
        }
        if self.ghosts.iter().any(|g| g.msg.id == entry.msg_id) {
            cx.toast_tone(Tone::Warning, "File isn't on this device");
            return;
        }
        match entry.download_state.as_str() {
            "Done" => self.cache_and_open(entry.msg_id, &entry.name, cx),
            "Undecipherable" => {
                cx.toast_tone(Tone::Warning, "Can't decrypt this file");
            }
            "InProgress" => {
                if let Some(chat) = self.chat.as_ref().map(|c| c.id) {
                    self.pending_open = Some(PendingOpen {
                        chat,
                        msg_id: entry.msg_id,
                        name: entry.name.clone(),
                    });
                }
                cx.toast(&format!("Downloading {}…", entry.name));
            }
            _ => {
                let Some(account) = self.account else {
                    return;
                };
                let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
                    return;
                };
                self.pending_open = Some(PendingOpen {
                    chat,
                    msg_id: entry.msg_id,
                    name: entry.name.clone(),
                });
                self.ask(
                    cx,
                    "download_full_message",
                    &format!("{account},{}", entry.msg_id),
                    Ask::DownloadRequested {
                        name: entry.name.clone(),
                        msg: entry.msg_id,
                    },
                );
            }
        }
    }

    fn cache_and_open(&mut self, msg_id: u32, name: &str, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let Some(cache) = cache_dir(cx) else {
            cx.toast_tone(Tone::Critical, "No cache folder");
            return;
        };
        let dir = cache.join("open").join(msg_id.to_string());
        if std::fs::create_dir_all(&dir).is_err() {
            cx.toast_tone(Tone::Critical, "Couldn't make a temp folder");
            return;
        }
        let path = dir.join(safe_filename(name));
        let _ = std::fs::remove_file(&path);
        let Some(path_str) = path.to_str() else {
            cx.toast_tone(Tone::Critical, "File name is not UTF-8");
            return;
        };
        self.ask(
            cx,
            "save_msg_file",
            &format!("{account},{msg_id},{}", q(path_str)),
            Ask::OpenFileReady { path },
        );
    }

    fn advance_pending(&mut self, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        if let Some((chat, msg_id, name)) = self
            .pending_save
            .as_ref()
            .map(|p| (p.chat, p.msg_id, p.name.clone()))
            && let Some((id, state)) = self.attachment_state(chat, msg_id, &name)
        {
            if state == "Done" {
                if let Some(pending) = self.pending_save.take()
                    && let Some(path_str) = pending.path.to_str()
                {
                    self.ask(
                        cx,
                        "save_msg_file",
                        &format!("{account},{id},{}", q(path_str)),
                        Ask::FileSaved { name: pending.name },
                    );
                }
            } else if matches!(state.as_str(), "Failure" | "Undecipherable") {
                self.pending_save = None;
                cx.toast_tone(Tone::Critical, &format!("Couldn't download {name}"));
            }
        }
        if let Some((chat, msg_id, name)) = self
            .pending_open
            .as_ref()
            .map(|p| (p.chat, p.msg_id, p.name.clone()))
            && let Some((id, state)) = self.attachment_state(chat, msg_id, &name)
        {
            if state == "Done" {
                self.pending_open = None;
                self.cache_and_open(id, &name, cx);
            } else if matches!(state.as_str(), "Failure" | "Undecipherable") {
                self.pending_open = None;
                cx.toast_tone(Tone::Critical, &format!("Couldn't download {name}"));
            }
        }
    }

    fn clear_pending_files(&mut self) {
        self.pending_save = None;
        self.pending_open = None;
        self.pending_delete_file = None;
        self.send_pick = None;
        self.save_pick = None;
    }

    fn delete_file(&mut self, cx: &mut Cx) {
        let Some(entry) = self.files.get(self.files_list.selected()).cloned() else {
            return;
        };
        if is_temp_id(entry.msg_id) {
            cx.toast_tone(Tone::Warning, "Still adding file");
            return;
        }
        let Some(account) = self.account else {
            return;
        };
        let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
            return;
        };
        cx.ask(
            D_FILE_DELETE,
            Dialog::confirm(
                "Delete file?",
                &format!("Delete \"{}\" from this chat?", entry.name),
            )
            .yes("delete")
            .danger()
            .hold(),
        );
        self.pending_delete_file = Some((account, chat, entry.msg_id, entry.name));
    }

    fn send_file(&mut self, path: PathBuf, cx: &mut Cx) {
        let Some(account) = self.account else {
            return;
        };
        let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
            return;
        };
        let bytes = match std::fs::metadata(&path) {
            Ok(m) if m.is_file() => m.len(),
            Ok(_) => {
                cx.toast_tone(Tone::Critical, "Not a file");
                return;
            }
            Err(e) => {
                cx.toast_tone(Tone::Critical, &format!("Couldn't read file: {e}"));
                return;
            }
        };
        let Some(path_str) = path.to_str() else {
            cx.toast_tone(Tone::Critical, "File name is not UTF-8");
            return;
        };
        let path_str = path_str.to_string();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        self.check_stuck_attachments(cx, true);
        let temp = self.alloc_temp_id();
        let provisional = Message {
            id: temp,
            text: String::new(),
            timestamp: unix_now(),
            is_info: false,
            error: None,
            view_type: guess_view_type(&name).to_string(),
            file_name: Some(name.clone()),
            file_path: Some(path_str.clone()),
            local_path: Some(path_str.clone()),
            file_bytes: bytes,
            download_state: "Done".into(),
            state: 20,
            sender: "You".into(),
            reactions: Vec::new(),
        };
        if let Some(view) = self.chat.as_mut().filter(|c| c.id == chat) {
            view.messages.push(provisional);
            view.stick_bottom.set(true);
        }
        self.sync_files();
        let params = format!(
            "{account},{chat},null,{}, {},null,null",
            q(&path_str),
            q(&name)
        );
        self.ask(
            cx,
            "misc_send_msg",
            &params,
            Ask::FileSent { chat, name, temp },
        );
    }

    fn alloc_temp_id(&mut self) -> u32 {
        let id = self.next_temp;
        self.next_temp = if id <= TEMP_ID_BASE + 1 {
            u32::MAX
        } else {
            id - 1
        };
        id
    }

    fn scroll_chat(&mut self, key: Key) {
        let Some(chat) = self.chat.as_ref() else {
            return;
        };
        let max = chat.max_scroll.get().max(0);
        let current = if chat.stick_bottom.get() {
            max
        } else {
            chat.scroll_y.get().clamp(0, max)
        };
        let step = chat.step.get().max(8);
        let page = (chat.viewport_h.get() - step).max(step);
        let next = match key {
            Key::Up => current - step,
            Key::Down => current + step,
            Key::Other(codes::PAGEUP) => current - page,
            Key::Other(codes::PAGEDOWN) => current + page,
            Key::Other(codes::HOME) => 0,
            Key::Other(codes::END) => max,
            _ => return,
        }
        .clamp(0, max);
        chat.scroll_y.set(next);
        chat.stick_bottom.set(next >= max);
    }

    fn create_chatmail(&mut self, cx: &mut Cx) {
        if self.configuring {
            return;
        }
        let Some(account) = self.setup_account() else {
            cx.toast_tone(Tone::Warning, "No account yet");
            return;
        };
        self.configuring = true;
        self.config_error = None;
        cx.busy("Creating chatmail account…");
        self.ask(
            cx,
            "init_transports",
            &format!("{account},null"),
            Ask::InitTransports(account),
        );
    }

    fn submit_email(&mut self, cx: &mut Cx) {
        let addr = self.setup_form.value(0).trim().to_string();
        if !addr.contains('@') || addr.contains(' ') {
            self.setup_form.error(0, "Enter an email address");
            return;
        }
        if self.setup_form.focus() == 0 && self.setup_form.value(1).is_empty() {
            self.setup_form.set_focus(1);
            return;
        }
        if self.setup_form.value(1).is_empty() {
            self.setup_form.error(1, "Enter the password");
            return;
        }
        if self.configuring {
            return;
        }
        let Some(account) = self.setup_account() else {
            cx.toast_tone(Tone::Warning, "No account yet");
            return;
        };
        self.configuring = true;
        self.config_error = None;
        cx.busy("Connecting to email…");
        let password = self.setup_form.take(1);
        let params = format!(
            "{account},{{\"addr\":{},\"password\":{}}}",
            q(&addr),
            q(&password)
        );
        password.into_bytes().fill(0);
        self.ask(
            cx,
            "add_or_update_transport",
            &params,
            Ask::AddTransport(account),
        );
    }

    fn handle_new_chat(&mut self, text: &str, cx: &mut Cx) {
        let text = text.trim();
        if text.is_empty() {
            cx.ask(
                D_NEW_CHAT,
                Dialog::text("New chat", "Email or invite")
                    .yes("open")
                    .error("Enter an address or invite"),
            );
            return;
        }
        let Some(account) = self.account_or_warn(cx) else {
            return;
        };
        if text.contains('@') && !text.contains(':') {
            let params = format!("{account},{},null", q(text));
            self.ask(cx, "create_contact", &params, Ask::NewContact);
        } else {
            let params = format!("{account},{}", q(text));
            self.ask(cx, "check_qr", &params, Ask::CheckQr(text.to_string()));
        }
    }

    fn on_reply(&mut self, reply: Reply, cx: &mut Cx) {
        match reply {
            Reply::Response { id, result } => {
                let ask = self.pending.remove(&id).unwrap_or(Ask::Ignore);
                self.on_response(ask, result, cx);
            }
            Reply::Event(value) => {
                self.on_event(&value, cx);
                self.next_event(cx);
            }
            Reply::EventError(_) => {
                if self.event_timer.is_none() {
                    self.event_timer = Some(cx.after(500));
                }
            }
            Reply::Closed => {
                self.server_error = Some("Delta Chat service stopped".into());
            }
        }
    }

    fn fail(&mut self, cx: &mut Cx, what: &str, err: &str) {
        self.configuring = false;
        cx.idle();
        let msg = short_error(err);
        cx.toast_tone(Tone::Critical, &format!("{what}: {msg}"));
    }

    fn on_response(&mut self, ask: Ask, result: Result<Value, String>, cx: &mut Cx) {
        match ask {
            Ask::Ignore => {}
            Ask::Accounts => match result {
                Ok(Value::Arr(items)) => {
                    let ids: Vec<u32> = items
                        .iter()
                        .filter_map(Value::as_int)
                        .filter_map(|n| u32::try_from(n).ok())
                        .collect();
                    if ids.is_empty() {
                        self.ask(cx, "add_account", "", Ask::AddAccount);
                    } else {
                        self.ask(cx, "get_selected_account_id", "", Ask::StartAccount(ids));
                    }
                }
                Ok(_) => self.server_error = Some("Bad account list".into()),
                Err(e) => {
                    self.server_error = Some(format!("Delta Chat: {}", short_error(&e)));
                }
            },
            Ask::StartAccount(ids) => {
                let selected = result
                    .ok()
                    .and_then(|v| v.as_int())
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|id| ids.contains(id))
                    .or_else(|| ids.first().copied());
                if let Some(id) = selected {
                    self.account = Some(id);
                    let p = id.to_string();
                    self.ask(cx, "is_configured", &p, Ask::CheckConfigured(id));
                }
            }
            Ask::AccountsList => match result {
                Ok(Value::Arr(items)) => {
                    let mut accounts = Vec::new();
                    for item in items {
                        let Some(id) = item
                            .get("id")
                            .and_then(Value::as_int)
                            .and_then(|n| u32::try_from(n).ok())
                        else {
                            continue;
                        };
                        let kind = item.str("kind").unwrap_or("");
                        let configured = matches!(kind, "Configured" | "configured");
                        let name = item.str("displayName").unwrap_or("").to_string();
                        accounts.push(AccountEntry {
                            id,
                            addr: String::new(),
                            name,
                            configured,
                        });
                    }
                    self.accounts = accounts;
                    self.sync_accounts_list();
                    let ids: Vec<u32> = self.accounts.iter().map(|a| a.id).collect();
                    for id in ids {
                        self.ask(cx, "list_transports", &id.to_string(), Ask::AccountAddr(id));
                    }
                }
                Ok(_) => self.toast_bad(cx, "Bad account list"),
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::AccountAddr(id) => {
                if let Ok(Value::Arr(items)) = result
                    && let Some(addr) = items.first().and_then(|v| v.str("addr"))
                    && let Some(a) = self.accounts.iter_mut().find(|a| a.id == id)
                {
                    a.addr = addr.to_string();
                }
                self.sync_accounts_list();
            }
            Ask::AddedAccount => match result {
                Ok(v) => {
                    if let Some(id) = v.as_int().and_then(|n| u32::try_from(n).ok()) {
                        self.pending_account = Some(id);
                        self.setup_list.select(0);
                        self.screen = Screen::Setup;
                    } else {
                        self.toast_bad(cx, "Couldn't add account");
                    }
                }
                Err(e) => self.toast_bad(cx, &format!("Couldn't add account: {}", short_error(&e))),
            },
            Ask::SwitchAccount(id) => match result {
                Ok(_) => {
                    self.finish_setup(id, cx);
                    cx.toast("Account switched");
                }
                Err(e) => self.toast_bad(cx, &format!("Couldn't switch: {}", short_error(&e))),
            },
            Ask::AccountRemoved => match result {
                Ok(_) => {
                    self.account = None;
                    self.pending_account = None;
                    self.configured = false;
                    self.chats.clear();
                    self.chats_loaded = false;
                    self.chat = None;
                    self.self_addr.clear();
                    self.connectivity = 0;
                    self.ghosts.clear();
                    self.screen = Screen::Starting;
                    self.ask(cx, "get_all_account_ids", "", Ask::AccountsAfterLogout);
                }
                Err(e) => {
                    self.toast_bad(cx, &format!("Couldn't sign out: {}", short_error(&e)));
                    self.reload_accounts(cx);
                }
            },
            Ask::AccountsAfterLogout => match result {
                Ok(Value::Arr(items)) => {
                    let ids: Vec<u32> = items
                        .iter()
                        .filter_map(Value::as_int)
                        .filter_map(|n| u32::try_from(n).ok())
                        .collect();
                    if let Some(id) = ids.first().copied() {
                        self.account = Some(id);
                        let p = id.to_string();
                        self.ask(cx, "select_account", &p, Ask::Ignore);
                        self.ask(cx, "is_configured", &p, Ask::CheckConfigured(id));
                    } else {
                        self.ask(cx, "add_account", "", Ask::AddAccount);
                    }
                }
                Ok(_) => self.reload_accounts(cx),
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::CancelAccount(id) => {
                self.pending_account = None;
                self.reload_accounts(cx);
                let _ = id;
            }
            Ask::IncomingNotice { chat } => {
                let (title, body) = match result {
                    Ok(v) => {
                        let name = v.str("chatName").unwrap_or("");
                        let prefix = v.str("summaryPrefix").unwrap_or("");
                        let text = v.str("summaryText").unwrap_or("");
                        let body = if text.is_empty() {
                            "New message".to_string()
                        } else if prefix.is_empty() {
                            text.to_string()
                        } else {
                            format!("{prefix}: {text}")
                        };
                        (name.to_string(), body)
                    }
                    Err(_) => (String::new(), "New message".to_string()),
                };
                self.post_chat_notice(chat, &title, &body, cx);
            }
            Ask::AddAccount => match result {
                Ok(v) => {
                    if let Some(id) = v.as_int().and_then(|n| u32::try_from(n).ok()) {
                        self.account = Some(id);
                        let p = id.to_string();
                        self.ask(cx, "is_configured", &p, Ask::CheckConfigured(id));
                    } else {
                        self.server_error = Some("Delta Chat could not make an account".into());
                    }
                }
                Err(e) => {
                    self.server_error = Some(format!("Delta Chat: {}", short_error(&e)));
                }
            },
            Ask::CheckConfigured(account) => match result {
                Ok(Value::Bool(true)) => {
                    self.config_error = None;
                    cx.idle();
                    if self.pending_account == Some(account) {
                        if let Some(old) = self.account {
                            self.ask(cx, "stop_io", &old.to_string(), Ask::Ignore);
                        }
                        self.ask(
                            cx,
                            "select_account",
                            &account.to_string(),
                            Ask::SwitchAccount(account),
                        );
                    } else {
                        self.finish_setup(account, cx);
                    }
                }
                Ok(_) => {
                    self.configuring = false;
                    cx.idle();
                    self.configured = false;
                    self.screen = Screen::Setup;
                    if let Some(err) = self.config_error.take() {
                        cx.toast_tone(Tone::Critical, &err);
                    }
                }
                Err(e) => self.fail(cx, "Couldn't check the account", &e),
            },
            Ask::InitTransports(account) => match result {
                Ok(_) => {
                    cx.idle();
                    self.configuring = false;
                    let p = account.to_string();
                    self.ask(cx, "is_configured", &p, Ask::CheckConfigured(account));
                }
                Err(e) => {
                    self.screen = Screen::Setup;
                    self.fail(cx, "Couldn't create the account", &e);
                }
            },
            Ask::AddTransport(account) => match result {
                Ok(_) => {
                    cx.idle();
                    self.configuring = false;
                    let p = account.to_string();
                    self.ask(cx, "is_configured", &p, Ask::CheckConfigured(account));
                }
                Err(e) => {
                    self.configuring = false;
                    cx.idle();
                    self.screen = Screen::Email;
                    let msg = short_error(&e);
                    self.setup_form.error(1, &msg);
                }
            },
            Ask::Transports => {
                if let Ok(Value::Arr(items)) = result
                    && let Some(first) = items.first()
                    && let Some(addr) = first.str("addr")
                {
                    self.self_addr = addr.to_string();
                }
            }
            Ask::Connectivity => {
                if let Ok(v) = result
                    && let Some(n) = v.as_int()
                    && let Ok(n) = u32::try_from(n)
                {
                    self.connectivity = n;
                    self.check_stuck_attachments(cx, false);
                }
            }
            Ask::ChatIds => match result {
                Ok(Value::Arr(items)) => {
                    let mut ids: Vec<u32> = items
                        .iter()
                        .filter_map(Value::as_int)
                        .filter_map(|n| u32::try_from(n).ok())
                        .collect();
                    ids.truncate(MAX_CHATS);
                    if ids.is_empty() {
                        self.chats.clear();
                        self.chats_loaded = true;
                        self.screen = Screen::Chats;
                        self.chat_list.set_len(0);
                        self.chat_list.select(0);
                        return;
                    }
                    let Some(account) = self.account else {
                        return;
                    };
                    let list = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
                    let params = format!("{account},[{list}]");
                    self.ask(
                        cx,
                        "get_chatlist_items_by_entries",
                        &params,
                        Ask::ChatItems(ids),
                    );
                }
                Ok(_) => {
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, "Bad chat list");
                }
                Err(e) => {
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, &short_error(&e));
                }
            },
            Ask::ChatItems(ids) => match result {
                Ok(Value::Obj(map)) => {
                    let mut chats = Vec::new();
                    for id in ids {
                        let key = id.to_string();
                        let Some(item) = map.iter().find(|(k, _)| *k == key).map(|(_, v)| v) else {
                            continue;
                        };
                        if !matches!(item.str("kind"), Some("ChatListItem" | "chatListItem")) {
                            continue;
                        }
                        let name = item.str("name").unwrap_or("Chat").to_string();
                        let s1 = item.str("summaryText1").unwrap_or("");
                        let s2 = item.str("summaryText2").unwrap_or("");
                        let raw_summary = if s1.is_empty() {
                            s2.to_string()
                        } else if s2.is_empty() {
                            s1.to_string()
                        } else {
                            format!("{s1} {s2}")
                        };
                        let summary = one_line(&raw_summary, 140);
                        let fresh = uint(item.get("freshMessageCounter"));
                        let is_group = item.str("chatType").is_some_and(|t| t != "Single");
                        let is_request =
                            matches!(item.get("isContactRequest"), Some(Value::Bool(true)));
                        let raw_color = item.str("color").unwrap_or("");
                        let color = chat_color(id, &name, raw_color);
                        let letter = chat_letter(&name);
                        let avatar_path = item
                            .str("profileImage")
                            .or_else(|| item.str("avatarPath"))
                            .unwrap_or("")
                            .to_string();
                        let avatar = self.load_avatar(&avatar_path);
                        let dm_contact = item
                            .get("dmChatContact")
                            .and_then(Value::as_int)
                            .and_then(|n| u32::try_from(n).ok())
                            .filter(|&id| id != 0);
                        chats.push(ChatItem {
                            id,
                            name,
                            summary,
                            fresh,
                            is_group,
                            is_request,
                            letter,
                            color,
                            avatar,
                            avatar_path,
                            dm_contact,
                        });
                    }
                    self.chats = chats;
                    self.chats_loaded = true;
                    self.chat_list.set_len(self.chats.len());
                    if self.screen == Screen::Starting {
                        self.screen = Screen::Chats;
                    }
                    if let Some(open) = self.pending_open_chat.take() {
                        if let Some(item) = self.chats.iter().find(|c| c.id == open).cloned() {
                            self.open_chat(&item, cx);
                        } else {
                            self.open_chat(
                                &ChatItem {
                                    id: open,
                                    name: "Chat".into(),
                                    summary: String::new(),
                                    fresh: 0,
                                    is_group: false,
                                    is_request: false,
                                    letter: 'C',
                                    color: chat_color(open, "Chat", ""),
                                    avatar: None,
                                    avatar_path: String::new(),
                                    dm_contact: None,
                                },
                                cx,
                            );
                        }
                    } else if let Some(chat) = self.chat.as_mut()
                        && let Some(item) = self.chats.iter().find(|c| c.id == chat.id)
                    {
                        chat.name = item.name.clone();
                        chat.is_group = item.is_group;
                        chat.dm_contact = item.dm_contact;
                        chat.avatar_path = item.avatar_path.clone();
                        chat.letter = item.letter;
                        chat.color = item.color;
                    }
                }
                Ok(_) => {
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, "Bad chat list");
                }
                Err(e) => {
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, &short_error(&e));
                }
            },
            Ask::MessageIds(chat) => match result {
                Ok(Value::Arr(items)) => {
                    let mut ids: Vec<u32> = items
                        .iter()
                        .filter_map(Value::as_int)
                        .filter_map(|n| u32::try_from(n).ok())
                        .collect();
                    if ids.len() > MAX_MESSAGES {
                        ids.drain(..ids.len() - MAX_MESSAGES);
                    }
                    let same_chat = self.chat.as_ref().is_some_and(|c| c.id == chat);
                    if !same_chat {
                        return;
                    }
                    if ids.is_empty() {
                        if let Some(c) = self.chat.as_mut() {
                            c.messages.clear();
                            c.loading = false;
                            c.stick_bottom.set(true);
                        }
                        self.inject_ghosts(chat);
                        self.refresh_ghost_reactions(chat, cx);
                        return;
                    }
                    let Some(account) = self.account else {
                        return;
                    };
                    let list = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
                    let params = format!("{account},[{list}]");
                    self.ask(cx, "get_messages", &params, Ask::Messages { chat, ids });
                }
                Ok(_) => self.toast_bad(cx, "Bad message list"),
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::Messages { chat, ids } => match result {
                Ok(Value::Obj(map)) => {
                    let mut messages = Vec::new();
                    let mut seen = Vec::new();
                    for id in ids {
                        let key = id.to_string();
                        let Some(item) = map.iter().find(|(k, _)| *k == key).map(|(_, v)| v) else {
                            continue;
                        };
                        if !matches!(item.str("kind"), Some("Message" | "message")) {
                            continue;
                        }
                        if let Some(m) = parse_message(item) {
                            seen.push(m.id);
                            messages.push(m);
                        }
                    }
                    let same_chat = self.chat.as_ref().is_some_and(|c| c.id == chat);
                    if !same_chat {
                        return;
                    }
                    if let Some(c) = self.chat.as_mut() {
                        let pending: Vec<Message> = c
                            .messages
                            .iter()
                            .filter(|m| is_temp_id(m.id))
                            .cloned()
                            .collect();
                        c.messages = messages;
                        for m in pending {
                            if !c.messages.iter().any(|x| x.id == m.id) {
                                c.messages.push(m);
                            }
                        }
                        c.loading = false;
                    }
                    self.inject_ghosts(chat);
                    self.sync_files();
                    self.advance_pending(cx);
                    self.check_stuck_attachments(cx, false);
                    self.refresh_ghost_reactions(chat, cx);
                    if let Some(account) = self.account
                        && !seen.is_empty()
                    {
                        let list = seen
                            .iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(",");
                        self.ask(
                            cx,
                            "markseen_msgs",
                            &format!("{account},[{list}]"),
                            Ask::Ignore,
                        );
                    }
                }
                Ok(_) => self.toast_bad(cx, "Bad messages"),
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::Sent { chat, text } => match result {
                Ok(_) => {
                    if self.chat.as_ref().is_some_and(|c| c.id == chat) {
                        self.refresh_messages(chat, cx);
                    }
                }
                Err(e) => {
                    let msg = short_error(&e);
                    if self.chat.as_ref().is_some_and(|c| c.id == chat) {
                        self.composer.set(&text);
                        self.composing = true;
                        cx.toast_tone(Tone::Critical, &format!("Not sent: {msg}"));
                    } else {
                        cx.toast_tone(Tone::Critical, &format!("Not sent: {msg}"));
                    }
                }
            },
            Ask::NewContact => match result {
                Ok(v) => {
                    if let (Some(contact), Some(account)) =
                        (v.as_int().and_then(|n| u32::try_from(n).ok()), self.account)
                    {
                        let params = format!("{account},{contact}");
                        self.ask(cx, "create_chat_by_contact_id", &params, Ask::NewChat);
                    }
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::NewChat => match result {
                Ok(v) => {
                    if let Some(chat) = v.as_int().and_then(|n| u32::try_from(n).ok()) {
                        self.pending_open_chat = Some(chat);
                        self.reload_chats(cx);
                    }
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::CheckQr(qr) => match result {
                Ok(v) => match v.str("kind").unwrap_or("") {
                    "askVerifyContact" => {
                        self.pending_invite = Some(qr);
                        cx.ask(
                            D_INVITE,
                            Dialog::confirm("Join chat?", "Use this contact invite?").yes("join"),
                        );
                    }
                    "askVerifyGroup" => {
                        let name = v.str("grpname").unwrap_or("this group");
                        self.pending_invite = Some(qr);
                        cx.ask(
                            D_INVITE,
                            Dialog::confirm("Join group?", &format!("Join \"{name}\"?"))
                                .yes("join"),
                        );
                    }
                    "askJoinBroadcast" => {
                        let name = v.str("name").unwrap_or("this channel");
                        self.pending_invite = Some(qr);
                        cx.ask(
                            D_INVITE,
                            Dialog::confirm("Join channel?", &format!("Join \"{name}\"?"))
                                .yes("join"),
                        );
                    }
                    _ => cx.toast_tone(Tone::Warning, "Not an email address or invite"),
                },
                Err(_) => cx.toast_tone(Tone::Warning, "Not an email address or invite"),
            },
            Ask::Joined => match result {
                Ok(v) => {
                    if let Some(chat) = v
                        .as_int()
                        .and_then(|n| u32::try_from(n).ok())
                        .filter(|&n| n > 0)
                    {
                        self.pending_open_chat = Some(chat);
                    }
                    self.reload_chats(cx);
                    cx.toast("Joining chat…");
                }
                Err(e) => self.toast_bad(cx, &format!("Couldn't join: {}", short_error(&e))),
            },
            Ask::CreatedGroup => match result {
                Ok(v) => {
                    if let Some(chat) = v.as_int().and_then(|n| u32::try_from(n).ok()) {
                        self.pending_open_chat = Some(chat);
                        self.reload_chats(cx);
                    }
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::AddMemberContact { chat } => match result {
                Ok(v) => {
                    if let (Some(contact), Some(account)) =
                        (v.as_int().and_then(|n| u32::try_from(n).ok()), self.account)
                    {
                        let params = format!("{account},{chat},{contact}");
                        self.ask(cx, "add_contact_to_chat", &params, Ask::AddedMember);
                    }
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::AddedMember => match result {
                Ok(_) => cx.toast("Member added"),
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::MarkAll => match result {
                Ok(_) => {
                    cx.toast("Marked read");
                    self.clear_all_notices(cx);
                    self.reload_chats(cx);
                    if let Some(chat) = self.chat.as_ref() {
                        let id = chat.id;
                        self.refresh_messages(id, cx);
                    }
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::Deleted => match result {
                Ok(_) => {
                    self.reload_chats(cx);
                    cx.toast("Deleted");
                }
                Err(e) => self.toast_bad(cx, &short_error(&e)),
            },
            Ask::Invite => match result {
                Ok(Value::Str(code)) => {
                    self.invite = code;
                    self.invite_loading = false;
                }
                Ok(_) => {
                    self.invite_loading = false;
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, "Bad invite");
                }
                Err(e) => {
                    self.invite_loading = false;
                    self.screen = Screen::Chats;
                    self.toast_bad(cx, &short_error(&e));
                }
            },
            Ask::FileSent { chat, name, temp } => match result {
                Ok(v) => {
                    let parsed = match &v {
                        Value::Arr(items) => items.get(1).and_then(parse_message),
                        _ => None,
                    };
                    if let Some(c) = self.chat.as_mut().filter(|c| c.id == chat) {
                        if let Some(mut m) = parsed {
                            if let Some(old) = c.messages.iter().find(|x| x.id == temp).cloned() {
                                if m.local_path.is_none() {
                                    m.local_path = old.local_path;
                                }
                                if let Some(pos) = c.messages.iter().position(|x| x.id == temp) {
                                    c.messages[pos] = m;
                                } else {
                                    c.messages.push(m);
                                }
                            } else if !c.messages.iter().any(|x| x.id == m.id) {
                                c.messages.push(m);
                            }
                        } else {
                            c.messages.retain(|x| x.id != temp);
                        }
                    }
                    self.sync_files();
                    cx.toast(&format!("Sending {name}…"));
                }
                Err(e) => {
                    if let Some(c) = self.chat.as_mut().filter(|c| c.id == chat) {
                        c.messages.retain(|x| x.id != temp);
                    }
                    self.sync_files();
                    cx.toast_tone(Tone::Critical, &format!("Not sent: {}", short_error(&e)));
                }
            },
            Ask::FileSaved { name } => match result {
                Ok(_) => cx.toast(&format!("Saved {name}")),
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't save: {}", short_error(&e)),
                    );
                }
            },
            Ask::DownloadRequested { name, msg } => match result {
                Ok(_) => cx.toast(&format!("Downloading {name}…")),
                Err(e) => {
                    if self.pending_save.as_ref().is_some_and(|p| p.msg_id == msg) {
                        self.pending_save = None;
                    }
                    if self.pending_open.as_ref().is_some_and(|p| p.msg_id == msg) {
                        self.pending_open = None;
                    }
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't download: {}", short_error(&e)),
                    );
                }
            },
            Ask::OpenFileReady { path } => match result {
                Ok(_) => cx.open_file(&path),
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't open: {}", short_error(&e)),
                    );
                }
            },
            Ask::FileDeleted { chat, name } => match result {
                Ok(_) => {
                    if self.chat.as_ref().is_some_and(|c| c.id == chat) {
                        self.refresh_messages(chat, cx);
                    }
                    self.sync_files();
                    cx.toast(&format!("Deleted {name}"));
                }
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't delete: {}", short_error(&e)),
                    );
                }
            },
            Ask::StuckCancelled { chat, name } => match result {
                Ok(_) => {
                    if self.chat.as_ref().is_some_and(|c| c.id == chat) {
                        self.refresh_messages(chat, cx);
                    }
                }
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't remove stuck file {name}: {}", short_error(&e)),
                    );
                }
            },
            Ask::ProfileName => {
                self.profile_name = match result {
                    Ok(Value::Str(s)) => s,
                    Ok(_) => String::new(),
                    Err(_) => self.profile_name.clone(),
                };
            }
            Ask::ProfileAvatar => {
                self.profile_avatar = match result {
                    Ok(Value::Str(s)) => s,
                    Ok(_) => String::new(),
                    Err(_) => self.profile_avatar.clone(),
                };
            }
            Ask::SavedProfile { message } => match result {
                Ok(_) => {
                    self.load_profile(cx);
                    cx.toast(message);
                }
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't save profile: {}", short_error(&e)),
                    );
                }
            },
            Ask::GhostReactions { chat, msg_id } => {
                if let Ok(value) = result {
                    let reactions = parse_reactions(Some(&value));
                    self.set_ghost_reactions(chat, msg_id, reactions);
                }
            }
            Ask::Reacted { removed } => match result {
                Ok(_) => {
                    if let Some(chat) = self.chat.as_ref().map(|c| c.id) {
                        self.refresh_messages(chat, cx);
                    }
                    cx.toast(if removed {
                        "Reaction removed"
                    } else {
                        "Reaction sent"
                    });
                }
                Err(e) => {
                    cx.toast_tone(
                        Tone::Critical,
                        &format!("Couldn't react: {}", short_error(&e)),
                    );
                }
            },
            Ask::ChatContact { chat } => match result {
                Ok(obj) => {
                    if let Some(info) = self.chat_info.as_mut().filter(|i| i.chat == chat) {
                        if let Some(name) = obj.str("displayName").filter(|s| !s.is_empty()) {
                            info.name = name.to_string();
                        }
                        info.address = obj.str("address").unwrap_or("").to_string();
                        info.status = obj.str("status").unwrap_or("").to_string();
                        let mut details = Vec::new();
                        match obj.str("freshness").unwrap_or("") {
                            "RecentlySeen" => details.push("Recently seen"),
                            "Old" => details.push("Seen a while ago"),
                            _ => {}
                        }
                        if matches!(obj.get("isBot"), Some(Value::Bool(true))) {
                            details.push("Bot");
                        }
                        if matches!(obj.get("isBlocked"), Some(Value::Bool(true))) {
                            details.push("Blocked");
                        }
                        info.details = details.join(" · ");
                        let path = obj
                            .str("profileImage")
                            .or_else(|| obj.str("avatarPath"))
                            .unwrap_or("");
                        if info.avatar.is_none() && !path.is_empty() {
                            info.avatar = decode_avatar(Path::new(path), AVATAR_LARGE_SIZE)
                                .ok()
                                .map(Rc::new);
                        }
                        info.loading = false;
                        info.error = None;
                    }
                }
                Err(e) => {
                    if let Some(info) = self.chat_info.as_mut().filter(|i| i.chat == chat) {
                        info.loading = false;
                        info.error = Some(format!("Couldn't load profile: {}", short_error(&e)));
                    }
                }
            },
            Ask::ChatContacts { chat } => match result {
                Ok(Value::Arr(ids)) => {
                    if self
                        .chat_info
                        .as_ref()
                        .is_some_and(|i| i.chat == chat && i.is_group)
                    {
                        if let Some(info) = self.chat_info.as_mut().filter(|i| i.chat == chat) {
                            info.details = format!("Members: {}", ids.len());
                            info.loading = false;
                        }
                    } else if let Some(id) = ids
                        .first()
                        .and_then(Value::as_int)
                        .and_then(|n| u32::try_from(n).ok())
                    {
                        if let Some(account) = self.account {
                            self.ask(
                                cx,
                                "get_contact",
                                &format!("{account},{id}"),
                                Ask::ChatContact { chat },
                            );
                        } else if let Some(info) = self.chat_info.as_mut() {
                            info.loading = false;
                        }
                    } else if let Some(info) = self.chat_info.as_mut() {
                        info.loading = false;
                        info.error = Some("No contact information".into());
                    }
                }
                Ok(_) => {
                    if let Some(info) = self.chat_info.as_mut().filter(|i| i.chat == chat) {
                        info.loading = false;
                        info.error = Some("Bad contact list".into());
                    }
                }
                Err(e) => {
                    if let Some(info) = self.chat_info.as_mut().filter(|i| i.chat == chat) {
                        info.loading = false;
                        info.error = Some(format!("Couldn't load profile: {}", short_error(&e)));
                    }
                }
            },
        }
    }

    fn toast_bad(&mut self, cx: &mut Cx, why: &str) {
        cx.toast_tone(Tone::Critical, why);
    }

    fn on_event(&mut self, value: &Value, cx: &mut Cx) {
        let Some(event) = value.get("event") else {
            return;
        };
        let kind = event.str("kind").unwrap_or("");
        match kind {
            "ConfigureProgress" => {
                let progress = event.get("progress").and_then(Value::as_int).unwrap_or(0);
                if progress == 0 {
                    let comment = event.str("comment").unwrap_or("Configuration failed");
                    let msg = short_error(comment);
                    self.config_error = Some(msg);
                    if self.configuring {
                        cx.busy(&format!(
                            "Failed: {}",
                            self.config_error.as_deref().unwrap_or("")
                        ));
                    }
                } else if progress >= 1000 {
                    if self.configuring {
                        cx.busy("Connected");
                    }
                } else if self.configuring {
                    let pct = (progress / 10).clamp(0, 100);
                    cx.busy(&format!("Configuring… {pct}%"));
                }
            }
            "ConnectivityChanged" => {
                if let Some(account) = self.account {
                    self.ask(
                        cx,
                        "get_connectivity",
                        &account.to_string(),
                        Ask::Connectivity,
                    );
                }
            }
            "AccountsItemChanged" => {
                if self.account.is_some() {
                    self.load_profile(cx);
                }
            }
            "MsgsChanged"
            | "IncomingMsg"
            | "MsgDelivered"
            | "MsgFailed"
            | "MsgRead"
            | "MsgReadCountChanged"
            | "MsgDeleted"
            | "ChatlistChanged"
            | "ChatlistItemChanged"
            | "ChatModified"
            | "ChatDeleted"
            | "ChatEphemeralTimerModified"
            | "PinnedMessagesChanged"
            | "ContactsChanged"
            | "MsgsNoticed"
            | "ReactionsChanged"
            | "IncomingReaction"
            | "SecurejoinInviterProgress"
            | "SecurejoinJoinerProgress" => {
                if kind == "IncomingMsg" {
                    let chat_id = uint(event.get("chatId"));
                    let msg_id = uint(event.get("msgId"));
                    let elsewhere = !self.in_front
                        || self
                            .chat
                            .as_ref()
                            .is_none_or(|c| c.id != chat_id || self.screen != Screen::Chat);
                    if elsewhere {
                        let count = self.notified.entry(chat_id).or_insert(0);
                        *count = count.saturating_add(1);
                        if let Some(account) = self.account
                            && msg_id > 0
                        {
                            self.ask(
                                cx,
                                "get_message_notification_info",
                                &format!("{account},{msg_id}"),
                                Ask::IncomingNotice { chat: chat_id },
                            );
                        } else {
                            self.post_chat_notice(chat_id, "", "New message", cx);
                        }
                    }
                }
                self.schedule_refresh(cx);
            }
            "Error" => {
                let msg = short_error(event.str("msg").unwrap_or("Delta Chat error"));
                if self.configuring {
                    self.config_error = Some(msg);
                } else {
                    cx.toast_tone(Tone::Critical, &msg);
                }
            }
            "Warning" => {
                if self.configuring
                    && let Some(msg) = event.str("msg")
                {
                    self.config_error = Some(short_error(msg));
                }
            }
            _ => {}
        }
    }
}

fn uint(v: Option<&Value>) -> u32 {
    v.and_then(Value::as_int)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn parse_message(value: &Value) -> Option<Message> {
    let id = value
        .get("id")?
        .as_int()
        .and_then(|n| u32::try_from(n).ok())?;
    let from_id = uint(value.get("fromId"));
    let sender_raw = value.get("sender");
    let display = sender_raw.and_then(|s| s.str("displayName")).unwrap_or("");
    let name = sender_raw.and_then(|s| s.str("name")).unwrap_or("");
    let addr = sender_raw.and_then(|s| s.str("address")).unwrap_or("");
    let sender = if from_id == SELF_ID {
        "You".to_string()
    } else if !display.is_empty() {
        display.to_string()
    } else if !name.is_empty() {
        name.to_string()
    } else {
        addr.to_string()
    };
    let text = value.str("text").unwrap_or("").to_string();
    let timestamp = value.get("timestamp").and_then(Value::as_int).unwrap_or(0);
    let is_info = matches!(value.get("isInfo"), Some(Value::Bool(true)));
    let error = value
        .str("error")
        .filter(|e| !e.is_empty())
        .map(ToString::to_string);
    let view_type = value.str("viewType").unwrap_or("Text").to_string();
    let file_name = value
        .str("fileName")
        .filter(|n| !n.is_empty())
        .map(ToString::to_string);
    let file_path = value
        .str("file")
        .filter(|p| !p.is_empty())
        .map(ToString::to_string);
    let download_state = value.str("downloadState").unwrap_or("Done").to_string();
    let file_bytes = value
        .get("fileBytes")
        .and_then(Value::as_int)
        .and_then(|n| u64::try_from(n).ok())
        .unwrap_or(0);
    let state = value
        .get("state")
        .and_then(Value::as_int)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0);
    let reactions = parse_reactions(value.get("reactions"));
    Some(Message {
        id,
        text,
        timestamp,
        is_info,
        error,
        view_type,
        file_name,
        file_path,
        local_path: None,
        file_bytes,
        download_state,
        state,
        sender,
        reactions,
    })
}

fn parse_reactions(value: Option<&Value>) -> Vec<Reaction> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(Value::Arr(items)) = value.get("reactions") else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|r| {
            let emoji = r.str("emoji")?.to_string();
            let count = r
                .get("count")
                .and_then(Value::as_int)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(1);
            let from_self = matches!(r.get("isFromSelf"), Some(Value::Bool(true)));
            Some(Reaction {
                emoji,
                count,
                from_self,
            })
        })
        .collect()
}

fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn pct_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn is_stuck_attachment(m: &Message, connected: bool) -> bool {
    connected
        && m.sender == "You"
        && m.state == 20
        && m.is_attachment()
        && m.timestamp > 0
        && unix_now().saturating_sub(m.timestamp) >= STUCK_SEND_SECS
}

fn shown_state(m: &Message, connected: bool) -> u32 {
    if is_stuck_attachment(m, connected) {
        26
    } else {
        m.state
    }
}

fn safe_filename(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let out: String = base.chars().filter(|c| !c.is_control()).take(80).collect();
    let out = out.trim();
    if out.is_empty() || out == "." || out == ".." {
        "file".into()
    } else {
        out.to_string()
    }
}

fn file_label(m: &Message) -> String {
    match m.file_name.as_deref() {
        Some(n) if !n.is_empty() => safe_filename(n),
        _ => attachment_kind(&m.view_type).to_string(),
    }
}

const CHAT_COLORS: [Color; 10] = [
    hex("#347700"),
    hex("#0078b8"),
    hex("#716700"),
    hex("#c47f00"),
    hex("#d12e6a"),
    hex("#9b59b6"),
    hex("#2aa198"),
    hex("#e06c75"),
    hex("#7a5c9c"),
    hex("#3d8b6d"),
];

fn chat_letter(name: &str) -> char {
    let ch = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .or_else(|| name.chars().find(|c| !c.is_whitespace()))
        .unwrap_or('#');
    ch.to_uppercase().next().unwrap_or(ch)
}

fn parse_core_color(raw: &str) -> Option<Color> {
    let raw = raw.strip_prefix('#').unwrap_or(raw);
    let raw = if raw.len() == 8 { raw.get(2..)? } else { raw };
    parse_hex(raw)
}

fn chat_color(id: u32, name: &str, raw: &str) -> Color {
    parse_core_color(raw).unwrap_or_else(|| {
        let mut h = 2_166_136_261u32;
        for b in name.bytes().chain(id.to_le_bytes()) {
            h ^= u32::from(b);
            h = h.wrapping_mul(16_777_619);
        }
        CHAT_COLORS[h as usize % CHAT_COLORS.len()]
    })
}

const AVATAR_MAX_PIXELS: u64 = 4_000_000;

fn decode_avatar(path: &Path, size: u32) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (rgba, w, h) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        decode_png_rgba(&bytes)?
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        decode_jpeg_rgba(&bytes)?
    } else {
        return Err("unsupported avatar picture".into());
    };
    if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) {
        return Err("empty avatar picture".into());
    }
    Ok(scale_avatar(&rgba, w, h, size))
}

fn decode_png_rgba(bytes: &[u8]) -> Result<(Vec<[u8; 4]>, u32, u32), String> {
    let limits = png::Limits {
        bytes: (AVATAR_MAX_PIXELS * 8) as usize,
    };
    let mut decoder = png::Decoder::new_with_limits(std::io::Cursor::new(bytes), limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (w, h) = reader.info().size();
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > AVATAR_MAX_PIXELS {
        return Err("avatar picture is too big".into());
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let px = buf.get(..info.buffer_size()).ok_or("short avatar PNG")?;
    let rgba = avatar_rgba(px, info.color_type);
    if rgba.len() != (info.width as usize) * (info.height as usize) {
        return Err("short avatar PNG".into());
    }
    Ok((rgba, info.width, info.height))
}

fn avatar_rgba(buf: &[u8], ct: png::ColorType) -> Vec<[u8; 4]> {
    match ct {
        png::ColorType::Rgba => buf
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect(),
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => buf.iter().map(|&g| [g, g, g, 255]).collect(),
    }
}

fn decode_jpeg_rgba(bytes: &[u8]) -> Result<(Vec<[u8; 4]>, u32, u32), String> {
    let mut decoder = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    let data = decoder.decode().map_err(|e| e.to_string())?;
    let info = decoder.info().ok_or("no avatar JPEG info")?;
    let (w, h) = (u32::from(info.width), u32::from(info.height));
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > AVATAR_MAX_PIXELS {
        return Err("avatar JPEG is too big".into());
    }
    let rgba: Vec<[u8; 4]> = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        jpeg_decoder::PixelFormat::L8 => data.iter().map(|&g| [g, g, g, 255]).collect(),
        jpeg_decoder::PixelFormat::L16 => data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| [p[0], p[0], p[0], 255])
            .collect(),
        jpeg_decoder::PixelFormat::CMYK32 => data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                let k = u16::from(255 - p[3]);
                let ch = |v: u8| ((u16::from(255 - v) * k + 127) / 255) as u8;
                [ch(p[0]), ch(p[1]), ch(p[2]), 255]
            })
            .collect(),
    };
    if rgba.len() != (w as usize) * (h as usize) {
        return Err("short avatar JPEG".into());
    }
    Ok((rgba, w, h))
}

fn scale_avatar(src: &[[u8; 4]], w: u32, h: u32, size: u32) -> Image {
    let side = w.min(h).max(1);
    let sx = (w - side) / 2;
    let sy = (h - side) / 2;
    let mut px = Vec::with_capacity((size * size) as usize);
    let mut alpha = Vec::with_capacity((size * size) as usize);
    for dy in 0..size {
        let y0 = sy + dy * side / size;
        let y1 = (sy + ((dy + 1) * side / size).max(dy * side / size + 1))
            .min(sy + side)
            .min(h);
        for dx in 0..size {
            let x0 = sx + dx * side / size;
            let x1 = (sx + ((dx + 1) * side / size).max(dx * side / size + 1))
                .min(sx + side)
                .min(w);
            let mut acc = [0u64; 4];
            let mut n = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let [r, g, b, a] = src[(y * w + x) as usize];
                    let a = u64::from(a);
                    acc[0] += u64::from(r) * a;
                    acc[1] += u64::from(g) * a;
                    acc[2] += u64::from(b) * a;
                    acc[3] += a;
                    n += 1;
                }
            }
            if acc[3] == 0 || n == 0 {
                px.push(rgb(0, 0, 0));
                alpha.push(0);
            } else {
                let ch = |v: u64| (v / acc[3]) as u8;
                px.push(rgb(ch(acc[0]), ch(acc[1]), ch(acc[2])));
                alpha.push((acc[3] / n) as u8);
            }
        }
    }
    let mut image = Image {
        w: size as i32,
        h: size as i32,
        px,
        alpha,
    };
    image.round((size / 4).max(4) as i32);
    image
}

fn is_temp_id(id: u32) -> bool {
    id >= TEMP_ID_BASE
}

fn guess_view_type(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "heic" | "heif" | "tif" | "tiff" => "Image",
        "gif" => "Gif",
        "mp3" | "ogg" | "opus" | "flac" | "wav" | "m4a" | "aac" => "Audio",
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "3gp" => "Video",
        _ => "File",
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn attachment_kind(view_type: &str) -> &'static str {
    match view_type {
        "Image" | "Gif" => "Photo",
        "Sticker" => "Sticker",
        "Voice" => "Voice message",
        "Audio" => "Audio",
        "Video" => "Video",
        _ => "File",
    }
}

fn attachment_icon(view_type: &str) -> &'static str {
    match view_type {
        "Image" | "Gif" | "Sticker" => "file-image",
        "Video" => "file-video",
        "Audio" | "Voice" => "file-music",
        _ => "file",
    }
}

fn human_size(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let kb = bytes as f64 / 1024.0;
    if kb < 1024.0 {
        return format!("{kb:.1} KB");
    }
    let mb = kb / 1024.0;
    if mb < 1024.0 {
        return format!("{mb:.1} MB");
    }
    format!("{:.1} GB", mb / 1024.0)
}

fn file_note(m: &Message, connected: bool) -> String {
    let size = human_size(m.file_bytes);
    let with_size = |base: &str| {
        if size.is_empty() {
            base.to_string()
        } else {
            format!("{base} · {size}")
        }
    };
    if m.sender == "You" {
        let base = match shown_state(m, connected) {
            20 => "Sending…",
            24 => "Not sent",
            26 => "Sent",
            28 => "Read",
            _ => "Ready",
        };
        return with_size(base);
    }
    match m.download_state.as_str() {
        "Available" => with_size("Not downloaded"),
        "InProgress" => "Downloading…".into(),
        "Failure" => "Download failed".into(),
        "Undecipherable" => "Can't decrypt".into(),
        _ => with_size("Ready"),
    }
}

fn message_copy_text(m: &Message) -> String {
    if !m.text.is_empty() {
        return m.text.clone();
    }
    if m.is_attachment() {
        return file_label(m);
    }
    match m.view_type.as_str() {
        "Text" | "" => String::new(),
        _ => message_body(m),
    }
}

fn message_body(m: &Message) -> String {
    let raw_name = m.file_name.as_deref().unwrap_or("");
    let name = if raw_name.is_empty() {
        String::new()
    } else {
        safe_filename(raw_name)
    };
    let named = |label: &str| {
        if name.is_empty() {
            format!("[{label}]")
        } else {
            format!("[{label}] {name}")
        }
    };
    if m.is_attachment() {
        let label = attachment_kind(&m.view_type);
        let mut body = if name.is_empty() {
            label.to_string()
        } else {
            name
        };
        if !m.text.is_empty() {
            body.push('\n');
            body.push_str(&m.text);
        }
        match m.download_state.as_str() {
            "Available" | "Failure" => body.push_str("\nNot downloaded. Open Files."),
            "Undecipherable" => body.push_str("\nUndecipherable"),
            "InProgress" => body.push_str("\nDownloading…"),
            _ => {}
        }
        return body;
    }
    if !m.text.is_empty() {
        return m.text.clone();
    }
    match m.view_type.as_str() {
        "Webxdc" => named("App"),
        "Vcard" => "[Contact]".into(),
        "Call" => "[Call]".into(),
        "Text" | "" => "(empty message)".into(),
        other => format!("[{other}]"),
    }
}

fn one_line(s: &str, max: usize) -> String {
    let flat: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > max {
        let mut out: String = flat.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        flat
    }
}

fn short_error(raw: &str) -> String {
    let line = raw
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or(raw)
        .trim();
    let line = line
        .strip_prefix("Error:")
        .unwrap_or(line)
        .trim()
        .trim_matches('“')
        .trim_matches('”')
        .trim_matches('"');
    if line.chars().count() > 110 {
        let mut out: String = line.chars().take(109).collect();
        out.push('…');
        out
    } else {
        line.to_string()
    }
}

fn cache_dir(cx: &mut Cx) -> Option<PathBuf> {
    let raw = cx.data_dir();
    let share = raw.parent()?;
    let home = share.parent()?.parent()?;
    let dir = home.join(".cache").join("gh0st-cpz-delta-chat");
    let _ = std::fs::remove_dir(&raw);
    std::fs::create_dir_all(&dir).ok()?;
    let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    Some(dir)
}

fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct ReactionChip {
    label: String,
    from_self: bool,
    width: i32,
}

struct ReactionRow {
    chips: Vec<ReactionChip>,
    width: i32,
}

struct Block {
    info: bool,
    outgoing: bool,
    failed: bool,
    header: String,
    icon: Option<&'static str>,
    icon_w: i32,
    lines: Vec<String>,
    reaction_rows: Vec<ReactionRow>,
    height: i32,
    bubble_w: i32,
    line_h: i32,
}

fn layout_reactions(t: &Theme, m: &Message, width: i32) -> Vec<ReactionRow> {
    let max_w = width.max(20);
    let gap = 4;
    let mut rows: Vec<ReactionRow> = Vec::new();
    let mut row = ReactionRow {
        chips: Vec::new(),
        width: 0,
    };
    for reaction in &m.reactions {
        if reaction.emoji.is_empty() {
            continue;
        }
        let mut label = reaction.emoji.clone();
        if reaction.count > 1 {
            label.push(' ');
            label.push_str(&reaction.count.to_string());
        }
        let width = (t.f.body.measure(&label) + 12).min(max_w);
        let needed = if row.chips.is_empty() {
            width
        } else {
            row.width + gap + width
        };
        if !row.chips.is_empty() && needed > max_w {
            rows.push(row);
            row = ReactionRow {
                chips: Vec::new(),
                width: 0,
            };
        }
        row.width = if row.chips.is_empty() {
            width
        } else {
            row.width + gap + width
        };
        row.chips.push(ReactionChip {
            label,
            from_self: reaction.from_self,
            width,
        });
    }
    if !row.chips.is_empty() {
        rows.push(row);
    }
    rows
}

fn block_layout(t: &Theme, width: i32, m: &Message, connected: bool) -> Block {
    let pad_h = 7;
    let pad_v = 4;
    let gap = 8;
    if m.is_info {
        let text = if m.text.is_empty() {
            "[Info]".to_string()
        } else {
            m.text.clone()
        };
        let lines = fold_paragraphs(t.f.small, &text, (width - 8).max(20));
        let height = lines.len() as i32 * t.f.small.line + 6;
        return Block {
            info: true,
            outgoing: false,
            failed: false,
            header: String::new(),
            icon: None,
            icon_w: 0,
            lines,
            reaction_rows: Vec::new(),
            height,
            bubble_w: 0,
            line_h: t.f.small.line,
        };
    }
    let mut body = message_body(m);
    if let Some(err) = &m.error {
        body.push('\n');
        body.push_str(err);
    }
    let icon = m.is_attachment().then(|| attachment_icon(&m.view_type));
    let icon_w = if icon.is_some() { 16 + 6 } else { 0 };
    let text_w = (width - 8 - 2 * pad_h - icon_w).max(20);
    let lines = fold_paragraphs(t.f.body, &body, text_w);
    let max_w = lines.iter().map(|l| t.f.body.measure(l)).max().unwrap_or(0);
    let bubble_w = (max_w + icon_w + 2 * pad_h).clamp(36, width - 8);
    let bubble_h = lines.len() as i32 * t.f.body.line + 2 * pad_v;
    let reaction_rows = layout_reactions(t, m, width - 8);
    let reaction_h = if reaction_rows.is_empty() {
        0
    } else {
        let chip_h = t.f.body.line + 4;
        2 + reaction_rows.len() as i32 * chip_h + (reaction_rows.len() as i32 - 1) * 2
    };
    let time = if m.timestamp > 0 {
        let tm = rt::local_at(m.timestamp);
        format!("  {:02}:{:02}", tm.hour, tm.minute)
    } else {
        String::new()
    };
    let outgoing = m.sender == "You";
    let (status, failed) = if outgoing {
        match shown_state(m, connected) {
            20 => ("  sending…", false),
            24 => ("  not sent", true),
            26 => ("  sent", false),
            28 => ("  read", false),
            _ if m.error.is_some() => ("  not sent", true),
            _ => ("", false),
        }
    } else {
        ("", false)
    };
    let header = format!("{}{}{}", m.sender, time, status);
    let height = t.f.small.line + bubble_h + reaction_h + gap;
    Block {
        info: false,
        outgoing,
        failed,
        header,
        icon,
        icon_w,
        lines,
        reaction_rows,
        height,
        bubble_w,
        line_h: t.f.body.line,
    }
}

fn fold_paragraphs(font: gh0st_ui::font::Font, text: &str, width: i32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut lines = fold(font, para, width);
        if lines.is_empty() {
            lines.push(String::new());
        }
        out.extend(lines);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

impl Page for DeltaChat {
    fn title(&self) -> &str {
        match self.screen {
            Screen::Starting => "Starting",
            Screen::Chat => self.chat.as_ref().map_or("Chat", |c| c.name.as_str()),
            Screen::ChatInfo => self
                .chat_info
                .as_ref()
                .map_or("Profile", |i| if i.is_group { "Group" } else { "Profile" }),
            Screen::Chats => "Chats",
            Screen::Copy => "Copy message",
            Screen::Files => "Files",
            Screen::Invite => "Invite",
            Screen::Profile => "Profile",
            Screen::Emoji if self.reaction_msg.is_some() => "React",
            Screen::Emoji => "Emoji",
            Screen::Accounts => "Accounts",
            Screen::Setup | Screen::Email if self.pending_account.is_some() => "Add account",
            _ => "Delta Chat",
        }
    }

    fn icon(&self) -> &str {
        APP_ICON
    }

    fn about(&self) -> &str {
        "Chats over email through Delta Chat. Messages are encrypted between Delta Chat users, on chatmail and other email servers. The account and its keys stay in ~/.local/share/gh0st-cpz-delta-chat."
    }

    fn status(&self) -> Option<(&str, Tone)> {
        if self.server_error.is_some() {
            return Some(("Stopped", Tone::Critical));
        }
        if self.configured && self.connectivity == 1000 {
            return Some(("Offline", Tone::Warning));
        }
        None
    }

    fn typing(&self) -> bool {
        self.screen == Screen::Email
            || (self.screen == Screen::Chat && self.composing)
            || (self.screen == Screen::Emoji && self.emoji_search.active())
    }

    fn bars(&self) -> Bars {
        match self.screen {
            Screen::Email => {
                if self.setup_form.focus() == 0 {
                    Bars::top().hints([("Esc", "back"), ("Enter", "next")])
                } else {
                    Bars::top().hints([("Esc", "back"), ("Alt", "show"), ("Enter", "connect")])
                }
            }
            Screen::Chat if self.composing => {
                Bars::top().hints([("Esc", "cancel"), ("Enter", "send")])
            }
            Screen::Emoji if self.emoji_search.active() => Bars::top().search(&self.emoji_search),
            _ => Bars::top(),
        }
    }

    fn commands(&self, c: &mut Commands) {
        match self.screen {
            Screen::Chats => {
                c.group("Chats");
                c.add(
                    Command::action(NEW_CHAT, "New chat")
                        .keys("n")
                        .chip(5, "plus", "New")
                        .opens(),
                );
                c.add(
                    Command::action(NEW_GROUP, "New group")
                        .keys("g")
                        .chip(6, "users", "Group")
                        .opens(),
                );
                c.add(
                    Command::action(MARK_ALL, "Mark all read")
                        .keys("m")
                        .chip(7, "check-check", "Read")
                        .enabled(!self.chats.is_empty()),
                );
                c.add(Command::action(RELOAD, "Reload").keys("r"));
                c.add(Command::action(MY_INVITE, "My invite").keys("i").opens());
                c.add(Command::action(PROFILE, "Profile").keys("p").opens());
                c.add(Command::action(ACCOUNT, "Account").keys("a").opens());
                c.add(Command::toggle(AUTOSTART, "Start automatically", self.autostart).keys("u"));
            }
            Screen::Chat => {
                c.group("Chat");
                c.add(
                    Command::action(SCROLL_UP, "Scroll up")
                        .keys("Up")
                        .keys_only()
                        .repeats(),
                );
                c.add(
                    Command::action(SCROLL_DOWN, "Scroll down")
                        .keys("Down")
                        .keys_only()
                        .repeats(),
                );
                c.add(
                    Command::action(SCROLL_PAGE_UP, "Page up")
                        .keys("PgUp")
                        .keys_only()
                        .repeats(),
                );
                c.add(
                    Command::action(SCROLL_PAGE_DOWN, "Page down")
                        .keys("PgDn")
                        .keys_only()
                        .repeats(),
                );
                c.add(
                    Command::action(SCROLL_TOP, "Top of chat")
                        .keys("Home")
                        .keys_only(),
                );
                c.add(
                    Command::action(SCROLL_BOTTOM, "Bottom of chat")
                        .keys("End")
                        .keys_only(),
                );
                if self.composing {
                    c.add(
                        Command::action(SEND_EMOJI, "Emoji at caret")
                            .keys("Ctrl+e")
                            .keys_only(),
                    );
                } else {
                    let is_group = self.chat.as_ref().is_some_and(|c| c.is_group);
                    let file_key = if is_group { 6 } else { 7 };
                    c.add(
                        Command::action(WRITE, "Write")
                            .keys("w")
                            .chip(5, "pencil", "Write")
                            .opens(),
                    );
                    c.add(Command::action(SEND_EMOJI, "Emoji").keys("e").opens());
                    c.add(
                        Command::action(REACT, "React to last received")
                            .keys("R")
                            .opens(),
                    );
                    c.add(
                        Command::action(COPY_MESSAGE, "Copy message")
                            .keys("C")
                            .opens(),
                    );
                    c.add(
                        Command::action(SEND_FILE, "Send file")
                            .keys("t")
                            .chip(file_key, "paperclip", "File")
                            .opens(),
                    );
                    if is_group {
                        c.add(
                            Command::action(ADD_MEMBER, "Add member")
                                .keys("a")
                                .chip(7, "user-plus", "Add")
                                .opens(),
                        );
                    }
                    c.add(Command::action(OPEN_FILES, "Files").keys("o").opens());
                    c.add(
                        Command::action(CHAT_PROFILE, "Chat profile")
                            .keys("i")
                            .opens(),
                    );
                    c.add(Command::action(MARK_READ, "Mark read").keys("m"));
                    c.add(Command::action(RELOAD, "Reload").keys("r"));
                    let label = if is_group {
                        "Leave group"
                    } else {
                        "Delete chat"
                    };
                    c.add(
                        Command::action(LEAVE_OR_DELETE, label)
                            .keys(if is_group { "l" } else { "d" })
                            .confirm()
                            .opens(),
                    );
                }
            }
            Screen::Emoji => {
                c.group("Emoji");
                if !self.emoji_search.active() {
                    c.add(
                        Command::action(EMOJI_FIND, "Search by name")
                            .keys("s")
                            .chip(6, "search", "Find")
                            .opens(),
                    );
                    for (id, label, key) in [
                        (EMOJI_LEFT, "Left", "Left"),
                        (EMOJI_RIGHT, "Right", "Right"),
                        (EMOJI_UP, "Up", "Up"),
                        (EMOJI_DOWN, "Down", "Down"),
                        (EMOJI_PAGE_UP, "Page up", "PgUp"),
                        (EMOJI_PAGE_DOWN, "Page down", "PgDn"),
                        (EMOJI_TOP, "First", "Home"),
                        (EMOJI_BOTTOM, "Last", "End"),
                    ] {
                        c.add(Command::action(id, label).keys(key).keys_only().repeats());
                    }
                }
            }
            Screen::Files => {
                c.group("Files");
                c.add(
                    Command::action(SAVE_FILE, "Save file")
                        .keys("s")
                        .chip(6, "download", "Save")
                        .enabled(!self.files.is_empty()),
                );
                c.add(
                    Command::action(FILES_DELETE, "Delete file")
                        .keys("d")
                        .enabled(!self.files.is_empty()),
                );
            }
            Screen::Invite => {
                c.group("Invite");
                c.add(
                    Command::action(COPY_INVITE, "Copy invite link")
                        .keys("C")
                        .chip(6, "copy", "Copy")
                        .enabled(!self.invite.is_empty() && !self.invite_loading),
                );
            }
            _ => {}
        }
    }

    fn command(&mut self, id: u32, _: Step, cx: &mut Cx) {
        match id {
            NEW_CHAT => {
                cx.ask(
                    D_NEW_CHAT,
                    Dialog::text("New chat", "Email or invite").yes("open"),
                );
            }
            NEW_GROUP => {
                cx.ask(
                    D_NEW_GROUP,
                    Dialog::text("New group", "Group name").yes("create"),
                );
            }
            MARK_ALL => {
                if let Some(account) = self.account {
                    self.ask(
                        cx,
                        "marknoticed_all_chats",
                        &account.to_string(),
                        Ask::MarkAll,
                    );
                }
            }
            RELOAD => {
                if self.core.as_ref().is_none_or(|c| c.closed) {
                    self.core = None;
                    self.start_core(cx);
                } else {
                    self.refresh_now(cx);
                }
            }
            MY_INVITE => {
                let Some(account) = self.account else {
                    return;
                };
                self.invite.clear();
                self.invite_loading = true;
                self.screen = Screen::Invite;
                self.ask(
                    cx,
                    "get_chat_securejoin_qr_code",
                    &format!("{account},null"),
                    Ask::Invite,
                );
            }
            PROFILE => {
                if self.account.is_none() {
                    return;
                }
                self.profile_list.select(0);
                self.screen = Screen::Profile;
                self.load_profile(cx);
            }
            ACCOUNT => {
                if self.account.is_some() {
                    self.open_accounts(cx);
                }
            }
            AUTOSTART => {
                self.autostart = !self.autostart;
                cx.settings().set_bool(AUTOSTART_KEY, self.autostart);
                cx.toast(if self.autostart {
                    "Starts automatically"
                } else {
                    "Starts only when opened"
                });
            }
            WRITE => self.start_composing(),
            SEND_EMOJI => self.open_emoji_picker(),
            EMOJI_FIND => self.start_emoji_search(),
            REACT => self.open_reaction_picker(cx),
            COPY_MESSAGE => self.open_copy_picker(cx),
            COPY_INVITE => self.copy_invite(cx),
            SCROLL_UP => self.scroll_chat(Key::Up),
            SCROLL_DOWN => self.scroll_chat(Key::Down),
            SCROLL_PAGE_UP => self.scroll_chat(Key::Other(codes::PAGEUP)),
            SCROLL_PAGE_DOWN => self.scroll_chat(Key::Other(codes::PAGEDOWN)),
            SCROLL_TOP => self.scroll_chat(Key::Other(codes::HOME)),
            SCROLL_BOTTOM => self.scroll_chat(Key::Other(codes::END)),
            EMOJI_UP => self.move_emoji(Key::Up),
            EMOJI_DOWN => self.move_emoji(Key::Down),
            EMOJI_LEFT => self.move_emoji(Key::Left),
            EMOJI_RIGHT => self.move_emoji(Key::Right),
            EMOJI_PAGE_UP => self.move_emoji(Key::Other(codes::PAGEUP)),
            EMOJI_PAGE_DOWN => self.move_emoji(Key::Other(codes::PAGEDOWN)),
            EMOJI_TOP => self.move_emoji(Key::Other(codes::HOME)),
            EMOJI_BOTTOM => self.move_emoji(Key::Other(codes::END)),
            SEND_FILE => self.pick_send_file(cx),
            SAVE_FILE => self.pick_save_file(cx),
            FILES_DELETE => self.delete_file(cx),
            OPEN_FILES => self.open_files(),
            CHAT_PROFILE => self.open_chat_profile(cx),
            ADD_MEMBER => {
                let Some(chat) = self.chat.as_ref() else {
                    return;
                };
                if !chat.is_group {
                    return;
                }
                cx.ask(
                    D_ADD_MEMBER,
                    Dialog::text("Add member", "Email address").yes("add"),
                );
            }
            MARK_READ => {
                let Some(account) = self.account else {
                    return;
                };
                let Some(chat) = self.chat.as_ref() else {
                    return;
                };
                let chat_id = chat.id;
                let ids: Vec<String> = chat.messages.iter().map(|m| m.id.to_string()).collect();
                self.ask(
                    cx,
                    "marknoticed_chat",
                    &format!("{account},{chat_id}"),
                    Ask::Ignore,
                );
                if !ids.is_empty() {
                    self.ask(
                        cx,
                        "markseen_msgs",
                        &format!("{account},[{}]", ids.join(",")),
                        Ask::Ignore,
                    );
                }
                self.clear_chat_notice(chat_id, cx);
                cx.toast("Marked read");
            }
            LEAVE_OR_DELETE => {
                let Some(chat) = self.chat.as_ref() else {
                    return;
                };
                if chat.is_group {
                    cx.ask(
                        D_DELETE,
                        Dialog::confirm("Leave group?", &format!("Leave \"{}\"?", chat.name))
                            .yes("leave")
                            .danger()
                            .hold(),
                    );
                } else {
                    cx.ask(
                        D_DELETE,
                        Dialog::confirm("Delete chat?", "Messages in this chat are removed.")
                            .yes("delete")
                            .danger()
                            .hold(),
                    );
                }
            }
            _ => {}
        }
    }

    fn answer(&mut self, id: u32, answer: Answer, cx: &mut Cx) {
        match (id, answer) {
            (D_NEW_CHAT, Answer::Yes(text)) => self.handle_new_chat(&text, cx),
            (D_NEW_GROUP, Answer::Yes(name)) => {
                let name = name.trim().to_string();
                if name.is_empty() {
                    cx.ask(
                        D_NEW_GROUP,
                        Dialog::text("New group", "Group name")
                            .yes("create")
                            .error("Enter a name"),
                    );
                    return;
                }
                let Some(account) = self.account_or_warn(cx) else {
                    return;
                };
                self.ask(
                    cx,
                    "create_group_chat",
                    &format!("{account},{},true", q(&name)),
                    Ask::CreatedGroup,
                );
            }
            (D_ADD_MEMBER, Answer::Yes(email)) => {
                let email = email.trim().to_string();
                if !email.contains('@') || email.contains(' ') {
                    cx.ask(
                        D_ADD_MEMBER,
                        Dialog::text("Add member", "Email address")
                            .yes("add")
                            .error("Enter an email address"),
                    );
                    return;
                }
                let Some(account) = self.account else {
                    return;
                };
                let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
                    return;
                };
                self.ask(
                    cx,
                    "create_contact",
                    &format!("{account},{},null", q(&email)),
                    Ask::AddMemberContact { chat },
                );
            }
            (D_INVITE, Answer::Yes(_)) => {
                if let (Some(qr), Some(account)) = (self.pending_invite.take(), self.account) {
                    self.ask(
                        cx,
                        "secure_join",
                        &format!("{account},{}", q(&qr)),
                        Ask::Joined,
                    );
                }
            }
            (D_FILE_DELETE, Answer::Yes(_)) => {
                if let Some((account, chat, id, name)) = self.pending_delete_file.take() {
                    if let Some(pos) = self
                        .ghosts
                        .iter()
                        .position(|g| g.chat == chat && g.msg.id == id)
                    {
                        let g = self.ghosts.remove(pos);
                        if let Some(local) = g.msg.local_path {
                            let _ = std::fs::remove_file(local);
                        }
                        if let Some(view) = self.chat.as_mut() {
                            view.messages.retain(|m| m.id != id);
                        }
                        self.save_ghosts();
                        self.sync_files();
                        cx.toast(&format!("Deleted {name}"));
                    } else {
                        self.ask(
                            cx,
                            "delete_messages",
                            &format!("{account},[{id}]"),
                            Ask::FileDeleted { chat, name },
                        );
                    }
                }
            }
            (D_FILE_DELETE, Answer::No) => {
                self.pending_delete_file = None;
            }
            (D_PROFILE_NAME, Answer::Yes(name)) => {
                let name = name.trim().to_string();
                let Some(account) = self.account else {
                    return;
                };
                let value = if name.is_empty() {
                    "null".to_string()
                } else {
                    q(&name)
                };
                self.ask(
                    cx,
                    "set_config",
                    &format!("{account},\"displayname\",{value}"),
                    Ask::SavedProfile {
                        message: "Name saved",
                    },
                );
            }
            (D_PROFILE_REMOVE_PHOTO, Answer::Yes(_)) => {
                let Some(account) = self.account else {
                    return;
                };
                self.ask(
                    cx,
                    "set_config",
                    &format!("{account},\"selfavatar\",null"),
                    Ask::SavedProfile {
                        message: "Photo removed",
                    },
                );
            }
            (D_ACCOUNT_LOGOUT, Answer::Yes(_)) => {
                if let Some(account) = self.account {
                    self.ask(
                        cx,
                        "remove_account",
                        &account.to_string(),
                        Ask::AccountRemoved,
                    );
                }
            }
            (D_DELETE, Answer::Yes(_)) => {
                let Some(account) = self.account else {
                    return;
                };
                let Some(chat) = self.chat.take() else {
                    return;
                };
                self.clear_pending_files();
                self.clear_chat_notice(chat.id, cx);
                self.files.clear();
                self.files_list.set_len(0);
                self.screen = Screen::Chats;
                self.composing = false;
                let method = if chat.is_group {
                    "leave_group"
                } else {
                    "delete_chat"
                };
                self.ask(cx, method, &format!("{account},{}", chat.id), Ask::Deleted);
            }
            _ => {}
        }
    }

    fn start(&mut self, cx: &mut Cx) {
        self.start_core(cx);
    }

    fn picked(&mut self, pick: Pick, paths: Option<Vec<PathBuf>>, cx: &mut Cx) {
        if self.send_pick == Some(pick) {
            self.send_pick = None;
            if let Some(path) = paths.and_then(|p| p.into_iter().next()) {
                self.send_file(path, cx);
            }
            return;
        }
        if self.avatar_pick == Some(pick) {
            self.avatar_pick = None;
            let Some(path) = paths.and_then(|p| p.into_iter().next()) else {
                return;
            };
            match std::fs::metadata(&path) {
                Ok(m) if m.is_file() => {}
                Ok(_) => {
                    cx.toast_tone(Tone::Critical, "Not a file");
                    return;
                }
                Err(e) => {
                    cx.toast_tone(Tone::Critical, &format!("Couldn't read file: {e}"));
                    return;
                }
            }
            let Some(path_str) = path.to_str() else {
                cx.toast_tone(Tone::Critical, "File name is not UTF-8");
                return;
            };
            let Some(account) = self.account else {
                return;
            };
            self.ask(
                cx,
                "set_config",
                &format!("{account},\"selfavatar\",{}", q(path_str)),
                Ask::SavedProfile {
                    message: "Photo updated",
                },
            );
            return;
        }
        if let Some((p, id, name)) = self.save_pick.as_ref()
            && *p == pick
        {
            let (id, name) = (*id, name.clone());
            self.save_pick = None;
            let Some(path) = paths.and_then(|p| p.into_iter().next()) else {
                return;
            };
            let Some(account) = self.account else {
                return;
            };
            if path.to_str().is_none() {
                cx.toast_tone(Tone::Critical, "Save path is not UTF-8");
                return;
            }
            let local = self
                .chat
                .as_ref()
                .and_then(|c| c.messages.iter().find(|m| m.id == id))
                .and_then(|m| m.local_path.clone());
            if let Some(local) = local {
                if path.exists() {
                    cx.toast_tone(Tone::Critical, "That file already exists");
                } else if let Err(e) = std::fs::copy(&local, &path) {
                    cx.toast_tone(Tone::Critical, &format!("Couldn't save: {e}"));
                } else {
                    cx.toast(&format!("Saved {name}"));
                }
                return;
            }
            if self.ghosts.iter().any(|g| g.msg.id == id) {
                cx.toast_tone(Tone::Warning, "File isn't on this device");
                return;
            }
            let state = self
                .files
                .iter()
                .find(|e| e.msg_id == id)
                .map(|e| e.download_state.clone())
                .or_else(|| {
                    self.chat.as_ref().and_then(|c| {
                        c.messages
                            .iter()
                            .find(|m| m.id == id)
                            .map(|m| m.download_state.clone())
                    })
                })
                .unwrap_or_else(|| "Available".into());
            if state == "Done" {
                if let Some(path_str) = path.to_str() {
                    self.ask(
                        cx,
                        "save_msg_file",
                        &format!("{account},{id},{}", q(path_str)),
                        Ask::FileSaved { name },
                    );
                }
            } else if state == "Undecipherable" {
                cx.toast_tone(Tone::Warning, "Can't decrypt this file");
            } else {
                let Some(chat) = self.chat.as_ref().map(|c| c.id) else {
                    return;
                };
                self.pending_save = Some(PendingSave {
                    chat,
                    msg_id: id,
                    name: name.clone(),
                    path,
                });
                self.ask(
                    cx,
                    "download_full_message",
                    &format!("{account},{id}"),
                    Ask::DownloadRequested { name, msg: id },
                );
            }
        }
    }

    fn stop(&mut self, cx: &mut Cx) {
        if let Some(core) = self.core.as_mut() {
            core.stop(cx);
        }
        self.composer.take().into_bytes().fill(0);
    }

    fn timer(&mut self, timer: Timer, cx: &mut Cx) {
        if self.refresh_timer == Some(timer) {
            self.refresh_timer = None;
            self.refresh_now(cx);
        }
        if self.event_timer == Some(timer) {
            self.event_timer = None;
            self.next_event(cx);
        }
        if self.unblock_timer == Some(timer) {
            self.unblock_timer = None;
            self.check_stuck_attachments(cx, true);
        }
    }

    fn ready(&mut self, watch: Watch, cx: &mut Cx) {
        let Some(core) = self.core.as_mut() else {
            return;
        };
        let replies = core.ready(watch);
        if !replies.is_empty() {
            for reply in replies {
                self.on_reply(reply, cx);
            }
            cx.redraw();
        }
    }

    fn exited(&mut self, pid: i32, _: Option<i32>, cx: &mut Cx) {
        if let Some(core) = self.core.as_ref()
            && core.pid() == pid
        {
            self.server_error = Some("Delta Chat service stopped".into());
            cx.toast_tone(Tone::Critical, "Delta Chat service stopped");
            cx.redraw();
        }
    }

    fn front(&mut self, front: bool, cx: &mut Cx) {
        self.in_front = front;
        if front {
            self.refresh_now(cx);
        }
    }

    fn network_changed(&mut self, cx: &mut Cx) {
        if self.configured {
            self.ask(cx, "maybe_network", "", Ask::Ignore);
        }
    }

    fn back(&mut self, cx: &mut Cx) -> bool {
        match self.screen {
            Screen::Email => {
                self.setup_form.take(1).into_bytes().fill(0);
                self.setup_form.clear_errors();
                self.screen = Screen::Setup;
                let _ = cx;
                false
            }
            Screen::Chat => {
                if self.composing {
                    self.composing = false;
                    self.composer.take().into_bytes().fill(0);
                } else {
                    self.clear_pending_files();
                    self.files.clear();
                    self.files_list.set_len(0);
                    self.copy_items.clear();
                    self.copy_list.set_len(0);
                    self.chat = None;
                    self.screen = Screen::Chats;
                }
                let _ = cx;
                false
            }
            Screen::ChatInfo => {
                self.chat_info = None;
                self.screen = Screen::Chat;
                let _ = cx;
                false
            }
            Screen::Copy => {
                self.screen = Screen::Chat;
                let _ = cx;
                false
            }
            Screen::Files => {
                self.screen = Screen::Chat;
                let _ = cx;
                false
            }
            Screen::Invite => {
                self.screen = Screen::Chats;
                let _ = cx;
                false
            }
            Screen::Profile => {
                self.screen = Screen::Chats;
                let _ = cx;
                false
            }
            Screen::Accounts => {
                self.screen = Screen::Chats;
                let _ = cx;
                false
            }
            Screen::Setup if self.pending_account.is_some() => {
                if let Some(id) = self.pending_account.take() {
                    self.ask(
                        cx,
                        "remove_account",
                        &id.to_string(),
                        Ask::CancelAccount(id),
                    );
                }
                self.screen = Screen::Accounts;
                false
            }
            Screen::Emoji => {
                if self.emoji_search.cancel() {
                    self.emoji_at = 0;
                    self.emoji_top = 0;
                } else {
                    self.close_emoji_picker();
                }
                let _ = cx;
                false
            }
            Screen::Starting => false,
            Screen::Setup | Screen::Chats => true,
        }
    }

    fn key(&mut self, key: Key, cx: &mut Cx) {
        match self.screen {
            Screen::Starting | Screen::Invite | Screen::ChatInfo => {}
            Screen::Setup => match self.setup_list.key(key) {
                Some(Action::Open(0)) => self.create_chatmail(cx),
                Some(Action::Open(1)) => {
                    self.setup_form = Form::new().text("Email address").password("Password");
                    self.screen = Screen::Email;
                }
                _ => {}
            },
            Screen::Email => {
                let Some(edit) = self.setup_form.key(key) else {
                    return;
                };
                if edit == Edit::Submit {
                    self.submit_email(cx);
                }
            }
            Screen::Chats => {
                if let Some(Action::Open(i)) = self.chat_list.key(key)
                    && let Some(item) = self.chats.get(i).cloned()
                {
                    self.open_chat(&item, cx);
                }
            }
            Screen::Copy => {
                if matches!(self.copy_list.key(key), Some(Action::Open(_))) {
                    self.copy_selected(cx);
                }
            }
            Screen::Files => {
                if let Some(Action::Open(i)) = self.files_list.key(key)
                    && let Some(entry) = self.files.get(i).cloned()
                {
                    self.open_file_entry(entry, cx);
                }
            }
            Screen::Accounts => {
                if let Some(Action::Open(i)) = self.accounts_list.key(key) {
                    if i < self.accounts.len() {
                        let entry = self.accounts[i].clone();
                        if self.account == Some(entry.id) {
                            self.reload_accounts(cx);
                        } else if entry.configured {
                            self.switch_account(entry.id, cx);
                        } else {
                            self.pending_account = Some(entry.id);
                            self.setup_list.select(0);
                            self.screen = Screen::Setup;
                        }
                    } else if i == self.accounts.len() {
                        self.ask(cx, "add_account", "", Ask::AddedAccount);
                    } else if let Some(account) = self.account {
                        let label = self
                            .accounts
                            .iter()
                            .find(|a| a.id == account)
                            .map(|a| {
                                if !a.addr.is_empty() {
                                    a.addr.clone()
                                } else if !a.name.is_empty() {
                                    a.name.clone()
                                } else {
                                    format!("account {}", a.id)
                                }
                            })
                            .unwrap_or_else(|| "this account".to_string());
                        cx.ask(
                            D_ACCOUNT_LOGOUT,
                            Dialog::confirm(
                                "Sign out?",
                                &format!(
                                    "Remove {label} from this device? Local chats and keys are deleted."
                                ),
                            )
                            .yes("sign out")
                            .danger()
                            .hold(),
                        );
                    }
                }
            }
            Screen::Profile => {
                if let Some(Action::Open(i)) = self.profile_list.key(key) {
                    match i {
                        0 => {
                            cx.ask(
                                D_PROFILE_NAME,
                                Dialog::text("Your name", "Shown to others")
                                    .value(&self.profile_name)
                                    .yes("save"),
                            );
                        }
                        1 => {
                            let pick = cx.pick(PickSpec::open().filter("Images", &["image/*"]));
                            self.avatar_pick = Some(pick);
                        }
                        2 => {
                            if self.profile_avatar.is_empty() {
                                return;
                            }
                            cx.ask(
                                D_PROFILE_REMOVE_PHOTO,
                                Dialog::confirm("Remove photo?", "Use initials instead.")
                                    .yes("remove"),
                            );
                        }
                        _ => {}
                    }
                }
            }
            Screen::Emoji => {
                if self.emoji_search.active() {
                    match self.emoji_search.key(key) {
                        Some(Edit::Changed) => {
                            self.emoji_at = 0;
                            self.emoji_top = 0;
                            return;
                        }
                        Some(Edit::Submit) => {
                            let results = self.emoji_results();
                            if let Some(&idx) = results.get(self.emoji_at) {
                                let emoji = EMOJIS[idx].ch;
                                self.insert_emoji(emoji, cx);
                            }
                            return;
                        }
                        Some(_) => return,
                        None => {}
                    }
                }
                if key == Key::Enter {
                    let results = self.emoji_results();
                    if let Some(&idx) = results.get(self.emoji_at) {
                        let emoji = EMOJIS[idx].ch;
                        self.insert_emoji(emoji, cx);
                    }
                    return;
                }
                self.move_emoji(key);
            }
            Screen::Chat => {
                if self.composing {
                    if key == Key::Ctrl('e') {
                        self.open_emoji_picker();
                        return;
                    }
                    if let Some(edit) = self.composer.key(key) {
                        if edit == Edit::Submit {
                            self.send_composer(cx);
                        }
                        return;
                    }
                    if matches!(
                        key,
                        Key::Up
                            | Key::Down
                            | Key::Other(
                                codes::PAGEUP | codes::PAGEDOWN | codes::HOME | codes::END
                            )
                    ) {
                        self.scroll_chat(key);
                    }
                    return;
                }
                match key {
                    Key::Up
                    | Key::Down
                    | Key::Other(codes::PAGEUP | codes::PAGEDOWN | codes::HOME | codes::END) => {
                        self.scroll_chat(key);
                    }
                    Key::Enter => self.start_composing(),
                    _ => {}
                }
            }
        }
    }

    fn draw(&self, ui: &mut Ui) {
        match self.screen {
            Screen::Starting => {
                if let Some(err) = &self.server_error {
                    ui.notice(
                        "triangle-alert",
                        Some(Tone::Critical),
                        "Delta Chat is not running",
                        err,
                        &[("8", "menu")],
                    );
                } else {
                    ui.message(APP_ICON, "Starting Delta Chat…");
                }
            }
            Screen::Setup => {
                if let Some(err) = &self.server_error {
                    ui.notice(
                        "triangle-alert",
                        Some(Tone::Critical),
                        "Delta Chat is not running",
                        err,
                        &[],
                    );
                    return;
                }
                ui.list(
                    &self.setup_list,
                    &[
                        Row::link("Create chatmail account")
                            .note("Free address on chatmail")
                            .icon("sparkles"),
                        Row::link("Use an email address")
                            .note("Existing IMAP/SMTP mailbox")
                            .icon("mail"),
                    ],
                );
            }
            Screen::Email => {
                ui.form(&self.setup_form);
            }
            Screen::Chats => {
                if self.chats.is_empty() {
                    ui.message(
                        APP_ICON,
                        if self.chats_loaded {
                            "No chats yet"
                        } else {
                            "Loading chats…"
                        },
                    );
                    return;
                }
                let counts: Vec<String> = self.chats.iter().map(|c| c.fresh.to_string()).collect();
                let items: Vec<widgets::AppItem> = self
                    .chats
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let tag = if c.fresh > 0 {
                            Some((counts[i].as_str(), Tone::Ok))
                        } else if c.is_request {
                            Some(("New", Tone::Warning))
                        } else {
                            None
                        };
                        let visual = match &c.avatar {
                            Some(image) => widgets::Visual::Image(image.as_ref()),
                            None => widgets::Visual::Letter {
                                ch: c.letter,
                                tint: c.color,
                            },
                        };
                        widgets::AppItem {
                            label: &c.name,
                            note: &c.summary,
                            visual,
                            pinned: false,
                            count: 0,
                            tag,
                        }
                    })
                    .collect();
                ui.apps(&self.chat_list, &items);
            }
            Screen::Chat => self.draw_chat(ui),
            Screen::ChatInfo => {
                if let Some(info) = &self.chat_info {
                    draw_chat_info(ui, info);
                }
            }
            Screen::Copy => {
                if self.copy_items.is_empty() {
                    ui.message("clipboard", "No messages to copy");
                    return;
                }
                let rows: Vec<Row> = self
                    .copy_items
                    .iter()
                    .map(|e| Row::link(&e.label).note(&e.note).icon(e.icon))
                    .collect();
                ui.list(&self.copy_list, &rows);
            }
            Screen::Files => {
                if self.files.is_empty() {
                    ui.message("file", "No files in this chat");
                    return;
                }
                let rows: Vec<Row> = self
                    .files
                    .iter()
                    .map(|e| {
                        Row::link(&e.name)
                            .note(&e.note)
                            .icon(attachment_icon(&e.view_type))
                    })
                    .collect();
                ui.list(&self.files_list, &rows);
            }
            Screen::Accounts => {
                let state = self.state_name();
                let labels: Vec<String> = self
                    .accounts
                    .iter()
                    .map(|a| {
                        if !a.addr.is_empty() {
                            a.addr.clone()
                        } else if !a.name.is_empty() {
                            a.name.clone()
                        } else {
                            format!("Account {}", a.id)
                        }
                    })
                    .collect();
                let notes: Vec<String> = self
                    .accounts
                    .iter()
                    .map(|a| {
                        let mut parts = Vec::new();
                        if !a.name.is_empty() && !a.addr.is_empty() && a.name != a.addr {
                            parts.push(a.name.clone());
                        }
                        if self.account == Some(a.id) {
                            parts.push(state.to_string());
                        }
                        if !a.configured {
                            parts.push("Not set up".to_string());
                        }
                        parts.join(" · ")
                    })
                    .collect();
                let mut rows: Vec<Row> = self
                    .accounts
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let mut row = Row::link(&labels[i]).icon("user");
                        if !notes[i].is_empty() {
                            row = row.note(&notes[i]);
                        }
                        if self.account == Some(a.id) {
                            row = row.value("Current");
                        }
                        row
                    })
                    .collect();
                rows.push(Row::link("Add account").icon("plus"));
                rows.push(Row::link("Sign out").icon("power").danger());
                ui.list(&self.accounts_list, &rows);
            }
            Screen::Invite => {
                if self.invite_loading {
                    ui.message(APP_ICON, "Making invite…");
                } else if self.invite.is_empty() {
                    ui.message(APP_ICON, "No invite");
                } else {
                    ui.qr(&self.invite, &[("Invite", &self.invite)]);
                }
            }
            Screen::Profile => {
                let name = if self.profile_name.is_empty() {
                    "Not set"
                } else {
                    self.profile_name.as_str()
                };
                let photo = if self.profile_avatar.is_empty() {
                    "Set"
                } else {
                    "Change"
                };
                let remove = if self.profile_avatar.is_empty() {
                    Row::link("Remove photo")
                        .disabled("No photo")
                        .icon("trash-2")
                } else {
                    Row::link("Remove photo").icon("trash-2").danger()
                };
                let rows = [
                    Row::link("Name").value(name).icon("user"),
                    Row::link("Photo").value(photo).icon("camera"),
                    remove,
                ];
                ui.list(&self.profile_list, &rows);
            }
            Screen::Emoji => {
                let results = self.emoji_results();
                if results.is_empty() {
                    ui.message("search", "No emoji match");
                } else {
                    let at = self.emoji_at.min(results.len() - 1);
                    draw_emoji_grid(ui, &results, at, self.emoji_top);
                }
            }
        }
    }
}

fn draw_emoji_grid(ui: &mut Ui, results: &[usize], at: usize, top: usize) {
    let t = *ui.theme();
    let area = ui.area();
    let pad = t.m.margin;
    let gap = t.m.gap;
    let usable_w = area.w - 2 * pad - t.m.scrollbar_w;
    let usable_h = area.h - 2 * t.m.grid_v;
    let cell_w = (usable_w - (EMOJI_COLS as i32 - 1) * gap) / EMOJI_COLS as i32;
    let cell_h = (usable_h - (EMOJI_ROWS as i32 - 1) * gap) / EMOJI_ROWS as i32;
    let side = cell_w.min(cell_h).max(20);
    let total_w = EMOJI_COLS as i32 * side + (EMOJI_COLS as i32 - 1) * gap;
    let total_h = EMOJI_ROWS as i32 * side + (EMOJI_ROWS as i32 - 1) * gap;
    let x0 = area.x + (area.w - t.m.scrollbar_w - total_w) / 2;
    let y0 = area.y + (area.h - total_h) / 2;
    let f = t.f.big;
    let em_size = (f.em * 1.08).round() as i32;
    let c = ui.canvas();
    for row in 0..EMOJI_ROWS {
        for col in 0..EMOJI_COLS {
            let i = (top + row) * EMOJI_COLS + col;
            let Some(&index) = results.get(i) else {
                continue;
            };
            let emoji = EMOJIS[index].ch;
            let r = Rect::new(
                x0 + col as i32 * (side + gap),
                y0 + row as i32 * (side + gap),
                side,
                side,
            );
            let selected = i == at;
            if selected {
                widgets::selection(c, &t, r);
            } else {
                c.round_rect(r, t.m.radius_large, t.c.surface);
            }
            let mut buf = [0u8; 4];
            let emoji = emoji.encode_utf8(&mut buf);
            let w = f.measure(emoji);
            let x = r.x + (r.w - w) / 2;
            let base = r.y + (r.h + em_size) / 2 - 1;
            f.draw(c, x, base, emoji, t.c.fg);
            if selected {
                widgets::tile_focus(c, &t, r);
            }
        }
    }
    let total_rows = results.len().div_ceil(EMOJI_COLS);
    let track = Rect::new(x0 + total_w + gap, y0, t.m.scrollbar_w, total_h);
    widgets::scrollbar(c, &t, track, top, EMOJI_ROWS, total_rows);
}

fn draw_chat_info(ui: &mut Ui, info: &ChatInfoView) {
    let t = *ui.theme();
    let area = ui.area();
    let c = ui.canvas();
    let size = AVATAR_LARGE_SIZE as i32;
    let margin = t.m.margin;
    let top = area.y + ((area.h - size) / 2).max(t.m.margin_v);
    let avatar = Rect::new(area.x + margin, top, size, size);
    if let Some(image) = &info.avatar {
        c.round_rect(avatar, t.m.radius_large, mix(t.c.surface, t.c.fg, 12));
        c.image(avatar.x, avatar.y, image);
    } else {
        c.round_rect(avatar, t.m.radius_large, info.color);
        let mut buf = [0u8; 4];
        let letter = info.letter.to_uppercase().next().unwrap_or(info.letter);
        let text = letter.encode_utf8(&mut buf);
        let f = t.f.big;
        let w = f.measure(text);
        let x = avatar.x + (avatar.w - w) / 2;
        let base = avatar.y + (avatar.h + f.cap()) / 2;
        f.draw(c, x, base, text, gh0st_ui::theme::on_tint(info.color));
    }
    let x = avatar.right() + 8;
    let w = (area.right() - margin - x).max(40);
    let mut y = top;
    let name_h = t.f.title.line;
    if y + name_h <= area.bottom() {
        t.f.title.draw_elided(
            c,
            x,
            y + (name_h + t.f.title.cap()) / 2,
            &info.name,
            w,
            t.c.fg,
        );
    }
    y += name_h + 2;
    let small = t.f.small;
    if !info.address.is_empty() && y + small.line <= area.bottom() {
        small.draw_elided(
            c,
            x,
            y + (small.line + small.cap()) / 2,
            &info.address,
            w,
            t.c.soft(),
        );
        y += small.line;
    }
    if !info.status.is_empty() && y + small.line <= area.bottom() {
        let lines = fold_paragraphs(small, &info.status, w);
        for line in lines.iter().take(2) {
            if y + small.line > area.bottom() {
                break;
            }
            small.draw(c, x, y + (small.line + small.cap()) / 2, line, t.c.muted);
            y += small.line;
        }
    }
    if y + small.line <= area.bottom() {
        let (text, color) = if let Some(err) = &info.error {
            (err.as_str(), t.c.critical)
        } else if info.loading {
            ("Loading profile…", t.c.muted)
        } else if info.details.is_empty() {
            (if info.is_group { "Group" } else { "Contact" }, t.c.muted)
        } else {
            (info.details.as_str(), t.c.muted)
        };
        small.draw_elided(c, x, y + (small.line + small.cap()) / 2, text, w, color);
    }
}

impl DeltaChat {
    fn draw_chat(&self, ui: &mut Ui) {
        let Some(chat) = self.chat.as_ref() else {
            return;
        };
        let t = *ui.theme();
        let area = ui.area();
        let field_extra = if self.composing {
            t.m.field_h + t.m.field_gap
        } else {
            0
        };
        let msg_rect = Rect::new(area.x, area.y, area.w, (area.h - field_extra).max(0));
        if chat.messages.is_empty() {
            if !self.composing {
                ui.message(
                    APP_ICON,
                    if chat.loading {
                        "Loading messages…"
                    } else {
                        "No messages yet"
                    },
                );
            }
        } else {
            let x = msg_rect.x + t.m.margin;
            let w = msg_rect.w - 2 * t.m.margin - t.m.scrollbar_w;
            let scroll = {
                let c = ui.canvas();
                let old = c.set_clip(msg_rect);
                draw_messages(
                    c,
                    &t,
                    Rect::new(x, msg_rect.y, w, msg_rect.h),
                    chat,
                    self.is_online(),
                );
                c.set_clip(old);
                chat.scroll_y.get()
            };
            let max = chat.max_scroll.get().max(0);
            let total = (max + chat.viewport_h.get()).max(1);
            let visible = chat.viewport_h.get().max(1);
            let c = ui.canvas();
            widgets::scrollbar(
                c,
                &t,
                Rect::new(x, msg_rect.y, w, msg_rect.h),
                scroll.max(0) as usize,
                visible as usize,
                total as usize,
            );
        }
        if self.composing {
            let fr = Rect::new(
                area.x + t.m.margin,
                area.bottom() - t.m.field_h,
                area.w - 2 * t.m.margin,
                t.m.field_h,
            );
            let c = ui.canvas();
            widgets::text_field(
                c,
                &t,
                fr,
                self.composer.text(),
                false,
                Some(self.composer.caret()),
                "Message",
            );
        }
    }
}

fn draw_messages(c: &mut gh0st_ui::Canvas, t: &Theme, r: Rect, chat: &ChatView, connected: bool) {
    let blocks: Vec<Block> = chat
        .messages
        .iter()
        .map(|m| block_layout(t, r.w, m, connected))
        .collect();
    let total_h: i32 = blocks.iter().map(|b| b.height).sum();
    let max_scroll = (total_h - r.h).max(0);
    chat.max_scroll.set(max_scroll);
    chat.viewport_h.set(r.h);
    chat.step.set(t.f.body.line.max(12));
    let top = if chat.stick_bottom.get() {
        max_scroll
    } else {
        chat.scroll_y.get().clamp(0, max_scroll)
    };
    chat.scroll_y.set(top);
    let pad_h = 7;
    let pad_v = 4;
    let mut y = r.y - top;
    for b in &blocks {
        let bottom = y + b.height;
        if bottom > r.y && y < r.bottom() {
            if b.info {
                let mut line_y = y + 2;
                for line in &b.lines {
                    if line_y >= r.y && line_y + t.f.small.line <= r.bottom() {
                        let lw = t.f.small.measure(line);
                        let lx = r.x + (r.w - lw) / 2;
                        let base = line_y + (t.f.small.line + t.f.small.cap()) / 2;
                        t.f.small.draw(c, lx, base, line, t.c.muted);
                    }
                    line_y += t.f.small.line;
                }
            } else {
                let header_color = if b.failed {
                    t.c.critical
                } else if b.outgoing {
                    t.c.accent
                } else {
                    t.c.soft()
                };
                if y >= r.y && y + t.f.small.line <= r.bottom() {
                    let hw = t.f.small.measure(&b.header).min(r.w);
                    let hx = if b.outgoing { r.x + r.w - hw } else { r.x };
                    let hbase = y + (t.f.small.line + t.f.small.cap()) / 2;
                    t.f.small
                        .draw_elided(c, hx, hbase, &b.header, r.w, header_color);
                }
                let bx = if b.outgoing {
                    r.x + r.w - b.bubble_w
                } else {
                    r.x
                };
                let by = y + t.f.small.line;
                let bubble_h = b.lines.len() as i32 * b.line_h + 2 * pad_v;
                let fill = if b.outgoing {
                    mix(t.c.surface, t.c.accent, 58)
                } else {
                    t.c.surface
                };
                c.round_rect(Rect::new(bx, by, b.bubble_w, bubble_h), t.m.radius, fill);
                if let Some(name) = b.icon {
                    let s = IconSize::Bar as i32;
                    let iy = by + pad_v + (b.line_h - s).max(0) / 2;
                    let ink = if b.outgoing { t.c.accent } else { t.c.soft() };
                    icon::draw(c, name, IconSize::Bar, bx + pad_h, iy, ink);
                }
                let mut line_y = by + pad_v;
                for line in &b.lines {
                    if line_y >= r.y && line_y + b.line_h <= r.bottom() {
                        let base = line_y + (b.line_h + t.f.body.cap()) / 2;
                        t.f.body.draw(c, bx + pad_h + b.icon_w, base, line, t.c.fg);
                    }
                    line_y += b.line_h;
                }
                if !b.reaction_rows.is_empty() {
                    let chip_h = b.line_h + 4;
                    let mut row_y = by + bubble_h + 2;
                    for row in &b.reaction_rows {
                        let mut chip_x = if b.outgoing {
                            r.x + r.w - row.width
                        } else {
                            r.x
                        };
                        for chip in &row.chips {
                            if row_y >= r.y && row_y + chip_h <= r.bottom() {
                                let fill = if chip.from_self {
                                    mix(t.c.surface, t.c.accent, 32)
                                } else {
                                    t.c.surface
                                };
                                c.round_rect(
                                    Rect::new(chip_x, row_y, chip.width, chip_h),
                                    t.m.radius,
                                    fill,
                                );
                                let base = row_y + (chip_h + t.f.body.cap()) / 2;
                                t.f.body.draw_elided(
                                    c,
                                    chip_x + 6,
                                    base,
                                    &chip.label,
                                    (chip.width - 12).max(1),
                                    t.c.fg,
                                );
                            }
                            chip_x += chip.width + 4;
                        }
                        row_y += chip_h + 2;
                    }
                }
            }
        }
        y = bottom;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reactions_parse_counts_and_the_self_flag() {
        let value = gh0st_core::json::parse(
            r#"{"reactionsByContact":{"10":["👍"]},"reactions":[{"emoji":"👍","count":2,"isFromSelf":true},{"emoji":"❤","count":1,"isFromSelf":false}]}"#
                .as_bytes(),
        )
        .unwrap();
        let reactions = parse_reactions(Some(&value));
        assert_eq!(reactions.len(), 2);
        assert_eq!(reactions[0].emoji, "👍");
        assert_eq!(reactions[0].count, 2);
        assert!(reactions[0].from_self);
        assert_eq!(reactions[1].emoji, "❤");
        assert_eq!(reactions[1].count, 1);
        assert!(!reactions[1].from_self);
    }

    #[test]
    fn copy_text_uses_the_caption_or_the_attachment_name() {
        let mut message = Message {
            id: 8,
            text: String::new(),
            timestamp: 0,
            is_info: false,
            error: None,
            view_type: "File".into(),
            file_name: Some("report.txt".into()),
            file_path: None,
            local_path: None,
            file_bytes: 0,
            download_state: "Done".into(),
            state: 26,
            sender: "Alice".into(),
            reactions: Vec::new(),
        };
        assert_eq!(message_copy_text(&message), "report.txt");
        message.text = "see attached".into();
        assert_eq!(message_copy_text(&message), "see attached");
        message.view_type = "Text".into();
        message.text.clear();
        assert!(message_copy_text(&message).is_empty());
    }

    #[test]
    fn ghost_reactions_update_the_ghost_and_the_open_chat() {
        let mut page = DeltaChat::new();
        let message = Message {
            id: 8,
            text: String::new(),
            timestamp: 0,
            is_info: false,
            error: None,
            view_type: "File".into(),
            file_name: Some("report.txt".into()),
            file_path: None,
            local_path: None,
            file_bytes: 0,
            download_state: "Done".into(),
            state: 26,
            sender: "You".into(),
            reactions: Vec::new(),
        };
        page.ghosts.push(Ghost {
            chat: 10,
            msg: message.clone(),
        });
        let mut view = ChatView::new(10, "Alice".into(), false);
        view.messages.push(message);
        page.chat = Some(view);
        page.set_ghost_reactions(
            10,
            8,
            vec![Reaction {
                emoji: "👍".into(),
                count: 1,
                from_self: false,
            }],
        );
        assert_eq!(page.ghosts[0].msg.reactions.len(), 1);
        let shown = &page.chat.as_ref().unwrap().messages[0];
        assert_eq!(shown.reactions.len(), 1);
        let block = block_layout(&Theme::default(), 150, shown, true);
        assert!(!block.reaction_rows.is_empty());
    }

    #[test]
    fn reaction_chips_wrap_inside_the_message_column() {
        let message = Message {
            id: 1,
            text: "Hello".into(),
            timestamp: 0,
            is_info: false,
            error: None,
            view_type: "Text".into(),
            file_name: None,
            file_path: None,
            local_path: None,
            file_bytes: 0,
            download_state: "Done".into(),
            state: 26,
            sender: "Alice".into(),
            reactions: vec![
                Reaction {
                    emoji: "👍".into(),
                    count: 2,
                    from_self: false,
                },
                Reaction {
                    emoji: "❤".into(),
                    count: 1,
                    from_self: true,
                },
            ],
        };
        let t = Theme::default();
        let block = block_layout(&t, 70, &message, true);
        assert!(!block.reaction_rows.is_empty());
        assert!(block.reaction_rows.len() >= 2);
        for row in &block.reaction_rows {
            assert!(row.width <= 62, "row overflowed: {}", row.width);
        }
        assert!(block.height > t.f.small.line + t.f.body.line + 8);
    }
}

#[cfg(test)]
mod help_tests {
    use super::*;

    fn keys(page: &DeltaChat) -> Vec<(u32, String)> {
        let mut commands = Commands::new();
        page.commands(&mut commands);
        commands
            .iter()
            .map(|command| (command.id(), command.keys_text()))
            .collect()
    }

    #[test]
    fn help_lists_scroll_reaction_and_emoji_shortcuts() {
        let mut page = DeltaChat::new();
        page.screen = Screen::Chat;
        page.chat = Some(ChatView::new(10, "Alice".into(), false));
        let chat = keys(&page);
        for (id, key) in [
            (SCROLL_UP, "Fn+F"),
            (SCROLL_DOWN, "Fn+X"),
            (SCROLL_PAGE_UP, "Fn+L"),
            (SCROLL_PAGE_DOWN, "Fn+M"),
            (SCROLL_TOP, "Fn+K"),
            (SCROLL_BOTTOM, "Fn+N"),
            (REACT, "R"),
            (COPY_MESSAGE, "C"),
            (CHAT_PROFILE, "i"),
        ] {
            assert!(
                chat.iter().any(|(c, k)| *c == id && k == key),
                "Help lacks {key} for command {id}: {chat:?}"
            );
        }
        page.composing = true;
        assert!(
            keys(&page)
                .iter()
                .any(|(id, key)| *id == SEND_EMOJI && key == "Ctrl+e")
        );
        page.composing = false;
        page.screen = Screen::Emoji;
        let emoji = keys(&page);
        for (id, key) in [
            (EMOJI_LEFT, "Fn+Z"),
            (EMOJI_RIGHT, "Fn+C"),
            (EMOJI_UP, "Fn+F"),
            (EMOJI_DOWN, "Fn+X"),
            (EMOJI_PAGE_UP, "Fn+L"),
            (EMOJI_PAGE_DOWN, "Fn+M"),
            (EMOJI_TOP, "Fn+K"),
            (EMOJI_BOTTOM, "Fn+N"),
        ] {
            assert!(
                emoji.iter().any(|(c, k)| *c == id && k == key),
                "Help lacks {key} for emoji command {id}: {emoji:?}"
            );
        }
    }
}

#[cfg(test)]
mod avatar_tests {
    use super::*;

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cpz-delta-avatar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn png_avatar() -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, 40, 20);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        let mut data = Vec::new();
        for y in 0..20u8 {
            for x in 0..40u8 {
                data.extend([x * 6, y * 10, 180, 255]);
            }
        }
        writer.write_image_data(&data).unwrap();
        drop(writer);
        out
    }

    #[test]
    fn avatars_decode_png_and_jpeg_to_a_rounded_tile() {
        let png = write_temp("avatar.png", &png_avatar());
        let from_png = decode_avatar(&png, AVATAR_SIZE).unwrap();
        assert_eq!((from_png.w, from_png.h), (24, 24));
        assert_eq!(from_png.alpha[12 * 24 + 12], 255);
        assert_eq!(from_png.alpha[0], 0, "the tile corners are rounded");
        let jpeg = write_temp("avatar.jpg", include_bytes!("../tests/support/avatar.jpg"));
        let from_jpeg = decode_avatar(&jpeg, AVATAR_SIZE).unwrap();
        assert_eq!((from_jpeg.w, from_jpeg.h), (24, 24));
        assert_eq!(from_jpeg.alpha[12 * 24 + 12], 255);
        let large = decode_avatar(&jpeg, AVATAR_LARGE_SIZE).unwrap();
        assert_eq!((large.w, large.h), (80, 80));
        let junk = write_temp("avatar.bin", b"not a picture");
        assert!(decode_avatar(&junk, AVATAR_SIZE).is_err());
    }
}

#[cfg(test)]
mod color_tests {
    use super::*;

    #[test]
    fn fallback_avatar_color_uses_the_core_hex() {
        assert_eq!(chat_color(10, "Alice", "#00347700"), hex("#347700"));
        assert_eq!(chat_color(11, "Team", "#00ff8000"), rgb(255, 128, 0));
        assert_eq!(chat_color(10, "Alice", "#347700"), hex("#347700"));
    }
}

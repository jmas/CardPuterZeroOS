//! The app against a stand-in Delta Chat core: setup, chats, messages,
//! compose and the menu, with frames under the design lint.

use cpz_delta_chat::app::DeltaChat;
use gh0st_app::PickMode;
use gh0st_app::testing::Driver;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

struct TestHome {
    _lock: MutexGuard<'static, ()>,
    old: Option<OsString>,
}

impl TestHome {
    fn enter(path: &Path) -> TestHome {
        static LOCK: Mutex<()> = Mutex::new(());
        let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::var_os("HOME");
        std::fs::create_dir_all(path).unwrap();
        // SAFETY: every test in this binary holds LOCK while HOME is set.
        unsafe {
            std::env::set_var("HOME", path);
        }
        TestHome { _lock: lock, old }
    }
}

impl Drop for TestHome {
    fn drop(&mut self) {
        // SAFETY: the lock is still held until after this drop returns.
        unsafe {
            match &self.old {
                Some(old) => std::env::set_var("HOME", old),
                None => std::env::remove_var("HOME"),
            }
        }
    }
}

fn server(scenario: &str) -> (PathBuf, PathBuf) {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cpz-delta-chat-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join(format!("fake-{scenario}.py"));
    let src = include_str!("support/fake_server.py").replace("__SCENARIO__", scenario);
    std::fs::write(&script, src).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let log = script.with_file_name(format!("fake-{scenario}.py.log"));
    (script, log)
}

fn requests(log: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(log) else {
        return Vec::new();
    };
    text.lines()
        .map(|l| {
            let method = l
                .split("\"method\":\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("")
                .to_string();
            (method, l.to_string())
        })
        .collect()
}

fn has(log: &Path, method: &str) -> bool {
    requests(log).iter().any(|(m, _)| m == method)
}

fn has_param(log: &Path, method: &str, needle: &str) -> bool {
    requests(log)
        .iter()
        .any(|(m, l)| m == method && l.contains(needle))
}

fn pump_until(d: &mut Driver, ms: u64, mut ok: impl FnMut(&mut Driver) -> bool) -> bool {
    let step = 20;
    let mut done = 0;
    while done < ms {
        d.pump(step);
        done += step;
        if ok(d) {
            return true;
        }
    }
    false
}

fn driver(script: PathBuf) -> (TestHome, Driver) {
    let home = script.parent().unwrap().join("home");
    let guard = TestHome::enter(&home);
    let d = Driver::in_home(DeltaChat::with_server(script), &home);
    (guard, d)
}

#[test]
fn fresh_setup_creates_a_chatmail_account_and_opens_the_list() {
    let (script, log) = server("fresh");
    let (_home, mut d) = driver(script);
    d.frame();
    assert!(
        pump_until(&mut d, 20000, |d| d.title() == "Delta Chat"),
        "starts on setup"
    );
    assert!(has(&log, "add_account"));
    d.keys("enter");
    assert!(
        pump_until(&mut d, 2000, |d| d.title() == "Chats"),
        "chatmail account is made and the list opens"
    );
    assert!(has(&log, "init_transports"));
    assert!(has(&log, "get_chatlist_entries"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    assert!(!d.quit());
}

#[test]
fn existing_email_setup_shows_the_error_then_connects() {
    let (script, log) = server("unconfigured");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Delta Chat"));
    d.frame();
    d.keys("down\nenter");
    d.pump(50);
    d.keys("type bad@example.org\nenter");
    d.keys("type bad\nenter");
    assert!(
        pump_until(&mut d, 20000, |_| has_param(
            &log,
            "add_or_update_transport",
            "bad@example.org"
        )),
        "asks the core to log in"
    );
    assert_eq!(d.title(), "Delta Chat", "a failed login stays on the form");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert_eq!(d.title(), "Delta Chat");
    d.keys("enter");
    d.pump(50);
    d.keys("type good@example.org\nenter");
    d.keys("type secret\nenter");
    assert!(
        pump_until(&mut d, 20000, |d| d.title() == "Chats"),
        "the second login works"
    );
    assert!(has_param(
        &log,
        "add_or_update_transport",
        "good@example.org"
    ));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_chat_opens_shows_messages_and_sends_text() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("enter");
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Alice"));
    assert!(has(&log, "get_messages"));
    assert!(has(&log, "markseen_msgs"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    // Scroll up through the history, then go back to the bottom.
    let before_scroll = d.frame().pixels().to_vec();
    d.keys("f\nf\nfn+l");
    assert!(
        d.picks().is_empty(),
        "f scrolls up, it does not pick a file"
    );
    assert_ne!(d.frame().pixels(), before_scroll.as_slice(), "scroll moves");
    let before_down = d.frame().pixels().to_vec();
    d.keys("x");
    assert_ne!(
        d.frame().pixels(),
        before_down.as_slice(),
        "x still scrolls down"
    );
    assert_eq!(d.title(), "Alice");
    d.keys("fn+n");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("enter");
    d.keys("type Hello from the test\nenter");
    assert!(
        pump_until(&mut d, 20000, |_| has_param(
            &log,
            "misc_send_text_message",
            "Hello from the test"
        )),
        "sends the composed text"
    );
    d.pump(300);
    let lint = d.lint();
    assert!(lint.is_empty(), "{lint:?}");
    // Esc goes back to the list, and Esc there does not quit.
    d.keys("esc");
    assert_eq!(d.title(), "Chats");
    d.keys("esc");
    assert!(!d.quit());
}

#[test]
fn new_chat_accepts_an_email_and_a_group_invite() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("n");
    assert_eq!(d.dialog().map(|d| d.0), Some("New chat"));
    d.keys("type bob@example.org\nenter");
    assert!(
        pump_until(&mut d, 20000, |d| d.title() == "Bob"),
        "the new chat opens"
    );
    assert!(has(&log, "create_contact"));
    assert!(has(&log, "create_chat_by_contact_id"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert!(
        pump_until(&mut d, 2000, |d| d.title() == "Chats"),
        "back on the chat list"
    );
    d.keys("n");
    d.keys("type https://i.delta.chat/#valid\nenter");
    assert!(pump_until(&mut d, 2000, |d| {
        d.dialog().map(|d| d.0) == Some("Join group?")
    }));
    assert_eq!(d.dialog().map(|d| d.0), Some("Join group?"));
    d.keys("enter");
    assert!(
        pump_until(&mut d, 20000, |_| has(&log, "secure_join")),
        "joins the invited group"
    );
    assert!(pump_until(&mut d, 4000, |d| d.title() == "Team"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn group_actions_and_mark_all_read_go_through_the_core() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("m");
    assert!(pump_until(&mut d, 3000, |_| has(
        &log,
        "marknoticed_all_chats"
    )));
    d.keys("down\nenter");
    assert!(pump_until(&mut d, 4000, |d| d.title() == "Team"));
    assert!(pump_until(&mut d, 2000, |_| has(&log, "get_messages")));
    d.keys("a");
    assert_eq!(d.dialog().map(|d| d.0), Some("Add member"));
    d.keys("type bob@example.org\nenter");
    assert!(
        pump_until(&mut d, 4000, |_| has(&log, "add_contact_to_chat")),
        "adds the member"
    );
    assert!(pump_until(&mut d, 300, |d| d.lint().is_empty()));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn files_are_sent_downloaded_and_saved() {
    let (script, log) = server("ready");
    let dir = script.parent().unwrap().join("work");
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("notes.txt");
    std::fs::write(&input, b"hello file").unwrap();
    let saved = dir.join("saved.txt");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());

    // Files lists the chat's attachments; Enter opens the selected one.
    d.keys("o");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Files"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.frame();
    d.keys("enter");
    assert!(
        pump_until(&mut d, 5000, |d| !d.opened_requests().is_empty()),
        "opens the file with its app"
    );
    for (_, path) in d.opened_requests() {
        assert_eq!(
            path.file_name().and_then(|n| n.to_str()),
            Some("report.txt")
        );
        assert_eq!(std::fs::read(path).unwrap(), b"file-content\n");
    }

    // Save the selected file through the file chooser.
    d.keys("s");
    assert_eq!(d.picks().len(), 1, "asks where to save");
    assert_eq!(d.picks()[0].mode, PickMode::Save);
    assert_eq!(d.picks()[0].name, "report.txt");
    d.answer_pick(Some(vec![saved.clone()]));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "save_msg_file")));
    assert_eq!(std::fs::read(&saved).unwrap(), b"file-content\n");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert_eq!(d.title(), "Alice");

    // Send a file picked from the device's files.
    d.keys("t");
    assert_eq!(d.picks().len(), 1, "asks for a file to send");
    assert_eq!(d.picks()[0].mode, PickMode::Open);
    d.answer_pick(Some(vec![input.clone()]));
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "misc_send_msg",
            "notes.txt"
        )),
        "sends the picked file"
    );
    assert!(has(&log, "misc_send_msg"));
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());

    // In the group, the picture is not downloaded yet: Save fetches it,
    // then writes it to the chosen place.
    d.keys("esc");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.frame();
    d.keys("down\nenter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Team"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("o");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Files"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("s");
    assert_eq!(d.picks().len(), 1);
    assert_eq!(d.picks()[0].mode, PickMode::Save);
    assert_eq!(d.picks()[0].name, "photo.png");
    let saved_photo = dir.join("photo.png");
    d.answer_pick(Some(vec![saved_photo.clone()]));
    assert!(
        pump_until(&mut d, 5000, |_| has(&log, "download_full_message")),
        "asks the core to download the available file"
    );
    d.pump(400);
    d.wait(200);
    d.pump(600);
    assert!(pump_until(&mut d, 5000, |_| {
        has_param(&log, "save_msg_file", "photo.png") && saved_photo.exists()
    }));
    assert_eq!(std::fs::read(&saved_photo).unwrap(), b"file-content\n");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_stuck_attachment_is_removed_before_sending_a_text() {
    let (script, log) = server("stuck");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("enter\ntype after stuck file\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(&log, "delete_messages", "8")),
        "removes the stuck attachment"
    );
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "misc_send_text_message",
            "after stuck file"
        )),
        "sends the text"
    );
    let lines = requests(&log);
    let del = lines.iter().position(|(m, _)| m == "delete_messages");
    let text = lines
        .iter()
        .position(|(m, _)| m == "misc_send_text_message");
    assert!(del.is_some() && text.is_some() && del < text);
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_reaction_on_a_stuck_attachment_is_fetched_after_ghosting() {
    let (script, log) = server("stuck_reaction");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("enter\ntype after stuck file\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(&log, "delete_messages", "8")),
        "removes the stuck attachment"
    );
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "get_message_reactions",
            "[1,8]"
        )),
        "fetches reactions for the removed attachment"
    );
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_message_can_be_picked_and_copied_to_the_clipboard() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("shift+c");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Copy message"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("enter");
    assert_eq!(d.title(), "Alice");
    assert_eq!(d.toast(), Some("Message copied"));
    assert_eq!(d.clipboard(), Some(&b"report.txt"[..]));
    d.keys("shift+c");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Copy message"));
    d.keys("up\nenter");
    assert_eq!(d.toast(), Some("Message copied"));
    let copied = String::from_utf8_lossy(d.clipboard().unwrap()).into_owned();
    assert!(
        copied.starts_with("A long message with enough words"),
        "{copied:?}"
    );
    d.keys("shift+c");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Copy message"));
    d.keys("esc");
    assert_eq!(d.title(), "Alice");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn my_invite_link_can_be_copied_to_the_clipboard() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("i");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Invite"));
    assert!(pump_until(&mut d, 3000, |_| has(
        &log,
        "get_chat_securejoin_qr_code"
    )));
    d.pump(200);
    d.keys("shift+c");
    assert_eq!(d.toast(), Some("Invite link copied"));
    assert_eq!(
        d.clipboard(),
        Some(&b"https://i.delta.chat/#invite-code-example"[..])
    );
    assert_eq!(d.title(), "Invite");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert_eq!(d.title(), "Chats");
}

#[test]
fn profile_edits_name_and_photo() {
    let (script, log) = server("ready");
    let dir = script.parent().unwrap().join("work");
    std::fs::create_dir_all(&dir).unwrap();
    let avatar = dir.join("avatar.png");
    std::fs::write(&avatar, b"png").unwrap();
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("p");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Profile"));
    assert!(pump_until(&mut d, 5000, |_| {
        has_param(&log, "get_config", "\"displayname\"")
            && has_param(&log, "get_config", "\"selfavatar\"")
    }));
    assert!(d.lint().is_empty(), "{:?}", d.lint());

    d.keys("enter");
    assert_eq!(d.dialog().map(|d| d.0), Some("Your name"));
    d.keys("backspace\nbackspace\ntype Alex Zero\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(&log, "set_config", "Alex Zero")),
        "saves the new name"
    );

    d.pump(100);
    d.keys("down\nenter");
    assert_eq!(d.picks().len(), 1, "asks for a photo");
    assert_eq!(d.picks()[0].mode, PickMode::Open);
    d.answer_pick(Some(vec![avatar]));
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "set_config",
            "avatar.png"
        )),
        "saves the picked photo"
    );

    d.pump(100);
    d.keys("down\nenter");
    assert_eq!(d.dialog().map(|d| d.0), Some("Remove photo?"));
    d.keys("enter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "set_config",
            "\"selfavatar\",null"
        )),
        "removes the photo"
    );
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Chats"));
}

#[test]
fn the_menu_and_help_draw_without_lint_errors() {
    let (script, _) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("8");
    assert!(d.menu_open());
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    d.keys("u");
    assert_eq!(d.toast(), Some("Starts only when opened"));
    d.keys("u");
    assert_eq!(d.toast(), Some("Starts automatically"));
    d.keys("fn+h");
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    d.keys("i");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Invite"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert_eq!(d.title(), "Chats");
    d.keys("enter");
    assert!(pump_until(&mut d, 4000, |d| d.title() == "Alice"));
    d.keys("8");
    assert!(d.menu_open());
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.terminate();
    assert!(d.quit());
}

#[test]
fn a_picked_file_appears_before_the_core_replies() {
    let (script, log) = server("slow_send");
    let dir = script.parent().unwrap().join("work");
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("notes.txt");
    std::fs::write(&input, b"hello file").unwrap();
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    let before = d.frame().pixels().to_vec();
    d.keys("t");
    assert_eq!(d.picks().len(), 1);
    d.answer_pick(Some(vec![input]));
    d.pump(100);
    assert!(has(&log, "misc_send_msg"), "the core got the request");
    assert_ne!(
        before,
        d.frame().pixels(),
        "the message shows while the core is still copying"
    );
    assert!(pump_until(&mut d, 5000, |_| has_param(
        &log,
        "misc_send_msg",
        "notes.txt"
    )));
    d.pump(1200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn emoji_picker_inserts_into_the_composer() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    d.pump(200);
    d.keys("e");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Emoji"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("right\nenter");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Alice"));
    d.keys("type hi\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "misc_send_text_message",
            "hi"
        )),
        "the emoji and text send"
    );
    let lines = requests(&log);
    assert!(
        lines
            .iter()
            .any(|(m, l)| { m == "misc_send_text_message" && l.contains("\\ud83d\\ude02hi") }),
        "the composer kept the picked emoji: {lines:?}"
    );
}

#[test]
fn emoji_search_filters_by_name() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    d.pump(200);
    d.keys("e");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Emoji"));
    d.pump(100);
    d.keys("s");
    d.pump(50);
    d.keys("type rocket");
    d.pump(100);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("enter");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Alice"));
    d.keys("type hi\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "misc_send_text_message",
            "hi"
        )),
        "the searched emoji and text send"
    );
    let lines = requests(&log);
    assert!(
        lines
            .iter()
            .any(|(m, l)| { m == "misc_send_text_message" && l.contains("\\ud83d\\ude80hi") }),
        "search picked the rocket emoji: {lines:?}"
    );
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn accounts_can_be_added_switched_and_signed_out() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("a");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Accounts"));
    assert!(pump_until(&mut d, 3000, |_| {
        has(&log, "get_all_accounts") && has_param(&log, "list_transports", "[1]")
    }));
    d.pump(100);
    assert!(d.lint().is_empty(), "{:?}", d.lint());

    // Add a chatmail account: the setup screen opens for the new id.
    d.keys("down\nenter");
    assert!(pump_until(&mut d, 1000, |_| has(&log, "add_account")));
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Add account"));
    d.keys("enter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "init_transports",
            "[2,null]"
        )),
        "the new account is configured"
    );
    assert!(
        pump_until(&mut d, 5000, |d| d.title() == "Chats"),
        "the new account opens"
    );
    assert!(has_param(&log, "select_account", "[2]"));
    assert!(has_param(&log, "stop_io", "[1]"));
    assert!(pump_until(&mut d, 3000, |_| has_param(
        &log, "start_io", "[2]"
    )));

    // Account list has account 1, account 2, Add account and Sign out.
    d.keys("a");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Accounts"));
    assert!(pump_until(&mut d, 3000, |_| {
        requests(&log)
            .iter()
            .filter(|(m, _)| m == "get_all_accounts")
            .count()
            >= 2
    }));
    d.pump(100);
    d.keys("enter");
    assert!(
        pump_until(&mut d, 5000, |d| d.title() == "Chats"),
        "switches to account 1"
    );
    assert!(has_param(&log, "select_account", "[1]"));
    assert!(has_param(&log, "stop_io", "[2]"));

    // Sign out the current account: account 2 becomes current.
    d.keys("a");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Accounts"));
    assert!(pump_until(&mut d, 3000, |_| {
        requests(&log)
            .iter()
            .filter(|(m, _)| m == "get_all_accounts")
            .count()
            >= 3
    }));
    d.pump(100);
    d.keys("down\ndown\ndown\nenter");
    assert_eq!(d.dialog().map(|d| d.0), Some("Sign out?"));
    d.keys("down 7").wait(800);
    assert!(
        pump_until(&mut d, 5000, |_| has_param(&log, "remove_account", "[1]")),
        "removes account 1"
    );
    assert!(
        pump_until(&mut d, 5000, |d| d.title() == "Chats"),
        "account 2 stays open"
    );
    assert!(has_param(&log, "start_io", "[2]"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn incoming_message_posts_a_notice_and_clears_it_on_open() {
    let (script, log) = server("incoming");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 3000, |_| has(&log, "get_messages")));
    d.keys("enter\ntype hi\nenter");
    assert!(pump_until(&mut d, 5000, |_| has_param(
        &log,
        "get_message_notification_info",
        "[1,5]"
    )));
    assert!(pump_until(&mut d, 3000, |d| {
        d.notices().iter().any(|n| n.tag == "chat-11")
    }));
    let n = d
        .notices()
        .into_iter()
        .find(|n| n.tag == "chat-11")
        .unwrap();
    assert_eq!(n.title, "Team");
    assert_eq!(n.body, "Bob: Works");
    assert_eq!(n.count, 1);

    d.keys("esc");
    assert!(pump_until(&mut d, 2000, |d| d.title() == "Chats"));
    d.keys("down\nenter");
    assert!(pump_until(&mut d, 3000, |d| d.title() == "Team"));
    assert!(pump_until(&mut d, 1000, |d| d.notices().is_empty()));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn reactions_on_a_sent_message_refresh_from_the_core() {
    let (script, log) = server("reaction");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(
        pump_until(&mut d, 5000, |_| {
            requests(&log)
                .iter()
                .filter(|(method, _)| method == "get_messages")
                .count()
                >= 2
        }),
        "ReactionsChanged asks the core for the messages again"
    );
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_reaction_targets_the_last_received_message_and_can_be_removed() {
    let (script, log) = server("reaction_send");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("enter");
    d.keys("type My note\nenter");
    assert!(
        pump_until(&mut d, 5000, |_| has_param(
            &log,
            "misc_send_text_message",
            "My note"
        )),
        "sends an own message after the received one"
    );
    d.pump(300);
    d.keys("shift+r");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "React"));
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("enter");
    assert!(pump_until(&mut d, 3000, |d| d.toast() == Some("Reaction sent")));
    assert!(has_param(&log, "send_reaction", "[1,6,["));
    assert!(
        !has_param(&log, "send_reaction", "[1,100,"),
        "the own message is not the reaction target"
    );
    assert!(pump_until(&mut d, 3000, |d| d.title() == "Alice"));
    d.pump(300);
    d.keys("shift+r");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "React"));
    d.keys("enter");
    assert!(pump_until(&mut d, 3000, |d| d.toast() == Some("Reaction removed")));
    assert!(has_param(&log, "send_reaction", "[1,6,[]]"));
    d.pump(100);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

#[test]
fn a_chat_profile_shows_the_contact_and_group_details() {
    let (script, log) = server("ready");
    let (_home, mut d) = driver(script);
    assert!(pump_until(&mut d, 20000, |d| d.title() == "Chats"));
    d.keys("enter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Alice"));
    assert!(pump_until(&mut d, 5000, |_| has(&log, "get_messages")));
    d.pump(200);
    d.keys("i");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Profile"));
    assert!(pump_until(&mut d, 3000, |_| has_param(
        &log,
        "get_contact",
        "[1,10]"
    )));
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
    d.keys("esc");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Alice"));
    d.keys("esc");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Chats"));
    d.keys("down\nenter");
    assert!(pump_until(&mut d, 5000, |d| d.title() == "Team"));
    d.pump(200);
    d.keys("i");
    assert!(pump_until(&mut d, 1000, |d| d.title() == "Group"));
    assert!(pump_until(&mut d, 3000, |_| has_param(
        &log,
        "get_chat_contacts",
        "[1,11]"
    )));
    d.pump(200);
    assert!(d.lint().is_empty(), "{:?}", d.lint());
}

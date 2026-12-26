//! Delta Chat's screens into mockups/cpz-delta-chat. Run from the workspace
//! root:
//!
//!     cargo run -p cpz-delta-chat --example mockups

use cpz_delta_chat::app::DeltaChat;
use gh0st_app::testing::Driver;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct Scene {
    name: &'static str,
    scenario: &'static str,
    keys: &'static str,
    wait_ms: u64,
}

#[cfg_attr(test, allow(dead_code))]
fn main() {
    let out = PathBuf::from("mockups/cpz-delta-chat");
    std::fs::create_dir_all(&out).unwrap();
    for s in scenes() {
        let mut d = scene(&s);
        d.save(&out.join(format!("{}.png", s.name))).unwrap();
    }
    println!("wrote {}", out.display());
}

fn scenes() -> [Scene; 10] {
    [
        Scene {
            name: "01-setup",
            scenario: "fresh",
            keys: "",
            wait_ms: 0,
        },
        Scene {
            name: "02-email",
            scenario: "unconfigured",
            keys: "down\nenter\ntype me@example.org",
            wait_ms: 0,
        },
        Scene {
            name: "03-chats",
            scenario: "ready",
            keys: "",
            wait_ms: 0,
        },
        Scene {
            name: "04-chat",
            scenario: "ready",
            keys: "enter",
            wait_ms: 200,
        },
        Scene {
            name: "05-compose",
            scenario: "ready",
            keys: "enter\nenter\ntype Hello Alice",
            wait_ms: 200,
        },
        Scene {
            name: "06-profile",
            scenario: "ready",
            keys: "p",
            wait_ms: 200,
        },
        Scene {
            name: "07-emoji",
            scenario: "ready",
            keys: "enter\ne",
            wait_ms: 200,
        },
        Scene {
            name: "08-accounts",
            scenario: "ready",
            keys: "a",
            wait_ms: 200,
        },
        Scene {
            name: "09-compose-emoji",
            scenario: "ready",
            keys: "enter\ne\nright\nenter\ntype hi",
            wait_ms: 200,
        },
        Scene {
            name: "10-chat-profile",
            scenario: "ready",
            keys: "enter\ni",
            wait_ms: 200,
        },
    ]
}

fn scene(s: &Scene) -> Driver {
    let script = fake_server(s.scenario);
    let mut d = Driver::new(DeltaChat::with_server(script));
    if s.scenario == "ready" {
        pump_until(&mut d, 1500, |d| d.title() == "Chats");
    } else {
        pump_until(&mut d, 1500, |d| d.title() == "Delta Chat");
        d.frame();
    }
    for step in s.keys.split('\n').filter(|k| !k.is_empty()) {
        d.keys(step);
    }
    if s.wait_ms > 0 {
        d.pump(s.wait_ms);
    }
    d
}

fn fake_server(scenario: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cpz-delta-chat-mock-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join(format!("fake-{scenario}.py"));
    let src = include_str!("../tests/support/fake_server.py").replace("__SCENARIO__", scenario);
    std::fs::write(&script, src).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    script
}

fn pump_until(d: &mut Driver, ms: u64, mut ok: impl FnMut(&mut Driver) -> bool) {
    let mut done = 0;
    while done < ms {
        d.pump(20);
        done += 20;
        if ok(d) {
            return;
        }
    }
}

#[test]
fn every_scene_keeps_the_design_rules() {
    for s in scenes() {
        let mut d = scene(&s);
        let found = d.lint();
        assert!(found.is_empty(), "{}: {found:#?}", s.name);
    }
}

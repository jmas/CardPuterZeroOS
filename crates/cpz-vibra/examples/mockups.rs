//! Vibra's screens into mockups/cpz-vibra. Run from the workspace root:
//!
//!     cargo run -p cpz-vibra --example mockups

use cpz_vibra::app::Vibra;
use gh0st_app::testing::Driver;
use std::path::{Path, PathBuf};

struct Scene {
    name: &'static str,
    keys: &'static str,
    wait_ms: u64,
}

#[cfg_attr(test, allow(dead_code))]
fn main() {
    let out = PathBuf::from("mockups/cpz-vibra");
    std::fs::create_dir_all(&out).unwrap();
    each_scene(|name, d| save(d, &out, name));
    println!("wrote {}", out.display());
}

#[test]
fn every_scene_keeps_the_design_rules() {
    let mut found = Vec::new();
    each_scene(|name, d| {
        for p in gh0st_app::gfx::theme::PALETTES {
            d.palette(p.name);
            found.extend(
                d.lint()
                    .into_iter()
                    .map(|f| format!("{name} {}: {f}", p.name)),
            );
        }
    });
    assert!(found.is_empty(), "{found:#?}");
}

fn each_scene(mut each: impl FnMut(&str, &mut Driver)) {
    let scenes = [
        Scene {
            name: "01-off",
            keys: "",
            wait_ms: 100,
        },
        Scene {
            name: "02-wave-on",
            keys: "c\nc\nc\nenter",
            wait_ms: 900,
        },
        Scene {
            name: "03-heartbeat-on",
            keys: "c\nc\nc\nc\nc\nenter",
            wait_ms: 500,
        },
        Scene {
            name: "04-climb-high",
            keys: "c\nc\nc\nc\nc\nc\nc\nc\n7\n7\n7\n7\n7\nenter",
            wait_ms: 1600,
        },
        Scene {
            name: "05-menu",
            keys: "8",
            wait_ms: 100,
        },
    ];
    for s in scenes {
        let mut d = Driver::new(Vibra::silent());
        for step in s.keys.split('\n').filter(|k| !k.is_empty()) {
            d.keys(step);
        }
        d.wait(s.wait_ms);
        each(s.name, &mut d);
    }
}

fn save(d: &mut Driver, out: &Path, name: &str) {
    d.save(&out.join(format!("{name}.png"))).unwrap();
}

//! Vibra's keys and Grove output, without a Grove port.

use cpz_vibra::app::Vibra;
use cpz_vibra::pattern::MODES;
use gh0st_app::testing::Driver;
use gh0st_core::config::Config;

fn config(d: &Driver) -> Config {
    let path = d.home().parent().unwrap().join("config.json");
    Config::load(&path)
}

#[test]
fn keys_step_patterns_and_levels_and_save_them() {
    let mut d = Driver::new(Vibra::silent());
    d.wait(50);
    d.keys("c");
    assert_eq!(config(&d).get_str("cpz-vibra.mode"), Some("Pulse"));
    d.keys("z");
    assert_eq!(config(&d).get_str("cpz-vibra.mode"), Some("Steady"));
    d.keys("z");
    assert_eq!(
        config(&d).get_str("cpz-vibra.mode"),
        Some(MODES[MODES.len() - 1].name),
        "Left wraps to the last pattern"
    );
    d.keys("c");
    assert_eq!(config(&d).get_str("cpz-vibra.mode"), Some("Steady"));
    // The Mode chip does the same.
    d.keys("6");
    assert_eq!(config(&d).get_str("cpz-vibra.mode"), Some("Pulse"));
    // More and Less stop at 10 and 1.
    d.keys("7\n7\n7\n7\n7\n7");
    assert_eq!(config(&d).get_int("cpz-vibra.level"), Some(10));
    d.keys("5");
    assert_eq!(config(&d).get_int("cpz-vibra.level"), Some(9));
    d.keys("5\n5\n5\n5\n5\n5\n5\n5\n5");
    assert_eq!(config(&d).get_int("cpz-vibra.level"), Some(1));
    d.keys("f");
    assert_eq!(config(&d).get_int("cpz-vibra.level"), Some(2));
    d.keys("x");
    assert_eq!(config(&d).get_int("cpz-vibra.level"), Some(1));
    // The menu's Port row switches the 5 V rail between Grove and Top.
    d.keys("8\ndown\ndown\ndown\nright");
    assert_eq!(config(&d).get_str("cpz-vibra.port"), Some("Top"));
    d.keys("right");
    assert_eq!(config(&d).get_str("cpz-vibra.port"), Some("Grove"));
}

#[test]
fn the_screen_keeps_vibras_palette_on_every_os_palette() {
    let mut mint = Driver::new(Vibra::silent());
    let mint_frame = mint.frame().pixels().to_vec();
    let mut nord = Driver::new(Vibra::silent());
    nord.palette("Nord");
    let nord_frame = nord.frame().pixels().to_vec();
    assert_eq!(mint_frame, nord_frame, "the app ignores the OS palette");
}

#[test]
fn the_app_draws_its_own_status_bar_in_its_palette() {
    let mut d = Driver::new(Vibra::silent());
    d.listen().shell_hello(&["5", "bar"]);
    let frame = d.frame().pixels().to_vec();
    let bars: Vec<String> = d
        .heard()
        .into_iter()
        .filter(|m| m.starts_with("bar"))
        .collect();
    assert!(bars.is_empty(), "the shell leaves the bar to the app");
    let bg = gh0st_ui::color::hex("#140b09");
    assert!(
        frame.iter().any(|&p| p != bg),
        "the app's own bar and ground draw"
    );
}

#[test]
fn the_output_runs_only_while_started() {
    let mut d = Driver::new(Vibra::silent());
    d.wait(50);
    assert!(d.idle_wakes(200) < 3, "an idle page runs no timer");
    d.keys("enter");
    assert!(d.idle_wakes(200) >= 4, "the stream wakes while it runs");
    d.keys("space");
    assert!(d.idle_wakes(200) < 3, "Space stops and the timer with it");
    d.keys("enter");
    assert!(d.idle_wakes(100) >= 2);
    d.keys("8");
    assert!(
        d.idle_wakes(200) < 3,
        "a menu over the page stops the stream"
    );
    d.keys("esc");
    d.keys("enter");
    d.keys("esc");
    assert!(!d.quit());
}

#[test]
fn it_keeps_running_behind_and_while_locked() {
    let mut d = Driver::new(Vibra::silent());
    d.wait(50);
    d.keys("enter");
    assert!(d.idle_wakes(100) >= 2);
    d.pause();
    assert!(d.idle_wakes(100) >= 2, "timers still feed the motor behind");
    d.locked(true);
    assert!(d.idle_wakes(100) >= 2, "locking the screen keeps it on");
    d.resume();
    d.locked(false);
    assert!(d.idle_wakes(100) >= 2);
    d.keys("enter");
    assert!(d.idle_wakes(200) < 3, "only an explicit stop ends it");
}

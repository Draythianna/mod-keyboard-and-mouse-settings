//! Native semantic Keyboard & Mouse input + dynamic K&M button prompt rewriting for GTA VI.
//!
//! Works inside any native `victory.exe` / `kelvaroq-engine.exe` runtime (not only
//! `default_emulator.dll`). If `default_emulator.dll` or an earlier mod has already patched the
//! input/prompt sites, this mod skips silently.
//!
//! Settings (`[mod]` in `mods/viper_kbm.toml` or `viper.toml`):
//! * `enabled`: `"true"` (default) or `"false"` / `"0"` to disable the mod.
//! * `layout`: `"default"` (default), `"classic"`, or `"left-handed"`.
//! * `prompts`: `"true"` (default) or `"false"` / `"0"` to disable prompt token rewriting.
//! * `trace`: `"false"` (default) or `"true"` / `"1"` to log semantic action transitions.
//! * `test_input`: `"false"` (default). Test farms only: `"true"` lets a test driver in the
//!   process (debugctl's `kbm` command) hold keys as if typed, also while the window has no focus
//!   (`test_input.rs`). Never set it for play.
//! * `bind_<action>`: override any individual binding (e.g. `bind_jump = "Space"`, `bind_weapon_wheel = "Tab"`).
//! * `mouse_look`: `"true"` (default) or `"false"` / `"0"`: move the camera with the mouse (raw mouse
//!   movement drives the right stick, and the cursor is held inside the window while playing).
//! * `mouse_sensitivity`: look speed multiplier, default `1.0`.
//! * `mouse_invert_y`: `"true"` to invert vertical look (default `"false"`).
//! * `mouse_deadzone`: `0.0` (default) to `0.9`; raise it if slow mouse movement doesn't turn the camera.
//! * `mouse_accel`: extra gain at high speed on foot, default `3.0` (`0` = linear).
//! * `mouse_aim_accel`: the same while aiming, default `8.0`.
//! * `mouse_aim_overdrive`: highest stick value while aiming, default `2.0` (`1.0` = normal full stick).
//! * `mouse_y_gain`: multiplier on vertical movement, default `1.8`.
//! * `weapon_wheel_scroll`: `"true"` (default) or `"false"`: scrolling opens the weapon wheel and steps through it.
//! * `weapon_wheel_hold`: seconds the wheel stays open after the last scroll, default `1.2`.
//! * `mouse_smoothing`: easing time in seconds, default `0.03` (`0` = off).
//!
//! Environment variable overrides:
//! * `VIPER_KBM=0` disables both K&M input and prompt rewriting.
//! * `VIPER_KBM_LAYOUT=default|classic|left-handed` overrides `layout`.
//! * `VIPER_KBM_PROMPTS=0` disables prompt rewriting.
//! * `VIPER_KBM_TRACE=1` enables trace logging.
//! * `VIPER_KBM_MOUSE=0` disables mouse look.
//! * `VIPER_KBM_TEST_INPUT=1` turns on `test_input` (test farms only).

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod icon_movie;
mod kbm;
mod kbm_prompts;
mod keycap_art;
mod test_input;

use viper::Mod;

viper::register!(register);

fn is_disabled_str(s: &str) -> bool {
    let t = s.trim();
    t == "0" || t.eq_ignore_ascii_case("false") || t.eq_ignore_ascii_case("off")
}

fn is_enabled_str(s: &str) -> bool {
    let t = s.trim();
    t == "1" || t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("on")
}

fn register(m: &mut Mod) {
    m.description("Native semantic Keyboard & Mouse controls and dynamic K&M button prompts.")
        .author("VIper");

    let env_kbm = viper::host::env_var("VIPER_KBM");
    let env_layout = viper::host::env_var("VIPER_KBM_LAYOUT");
    let env_prompts = viper::host::env_var("VIPER_KBM_PROMPTS");
    let env_trace = viper::host::env_var("VIPER_KBM_TRACE");
    let env_mouse = viper::host::env_var("VIPER_KBM_MOUSE");

    let kbm_disabled = env_kbm.as_deref().is_some_and(is_disabled_str)
        || m.setting("enabled").is_some_and(is_disabled_str);
    if kbm_disabled {
        viper::log!("kbm            disabled");
        return;
    }

    let layout = env_layout
        .as_deref()
        .or_else(|| m.setting("layout"))
        .map(kbm::Layout::parse)
        .unwrap_or_default();

    let mut bindings = kbm::KeyBindings::for_layout(layout);
    bindings.apply_settings(|key| m.setting(key));

    let trace = env_trace.as_deref().is_some_and(is_enabled_str)
        || m.setting("trace").is_some_and(is_enabled_str);

    let prompts_enabled = !env_prompts.as_deref().is_some_and(is_disabled_str)
        && !m.setting("prompts").is_some_and(is_disabled_str);

    let mut mouse = kbm::MouseConfig::default();
    if env_mouse.as_deref().is_some_and(is_disabled_str)
        || m.setting("mouse_look").is_some_and(is_disabled_str)
    {
        mouse.enabled = false;
    }
    if let Some(v) = m
        .setting("mouse_sensitivity")
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && *v > 0.0)
    {
        mouse.sensitivity = v;
    }
    if let Some(v) = m
        .setting("mouse_deadzone")
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
    {
        mouse.deadzone = v.clamp(0.0, 0.9);
    }
    {
        let num = |key: &str, lo: f32, hi: f32, slot: &mut f32| {
            if let Some(v) = m
                .setting(key)
                .and_then(|s| s.trim().parse::<f32>().ok())
                .filter(|v| v.is_finite())
            {
                *slot = v.clamp(lo, hi);
            }
        };
        num("mouse_accel", 0.0, 20.0, &mut mouse.accel);
        num("mouse_aim_accel", 0.0, 30.0, &mut mouse.aim_accel);
        num("mouse_aim_overdrive", 1.0, 4.0, &mut mouse.aim_overdrive);
        num("mouse_y_gain", 0.1, 5.0, &mut mouse.y_gain);
        num("mouse_smoothing", 0.0, 0.3, &mut mouse.smoothing);
    }
    mouse.wheel_popup = !m.setting("weapon_wheel_scroll").is_some_and(is_disabled_str);
    if let Some(v) = m
        .setting("weapon_wheel_hold")
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
    {
        mouse.wheel_hold = v.clamp(0.3, 5.0);
    }
    mouse.invert_y = m.setting("mouse_invert_y").is_some_and(is_enabled_str);

    let base = viper::hooks::game_base();
    let size = viper::hooks::game_size();
    if base == 0 || size == 0 {
        return;
    }

    // SAFETY: `base..base + size` is the mapped Scarlett 1.0.2.1 game image.
    match unsafe { kbm::install(base, size, bindings, trace, mouse) } {
        Ok(kbm::InstallOutcome::Installed) => {}
        Ok(kbm::InstallOutcome::AlreadyOwned) => {
            viper::log!(
                "kbm            0x007A42EC already patched by another module; skipping kbm_prompts install"
            );
            return;
        }
        Err(e) => {
            viper::log!("kbm            not installed: {e}; skipping kbm_prompts install");
            return;
        }
    }

    if crate::test_input::switch_on() || m.setting("test_input").is_some_and(is_enabled_str) {
        let published = kbm::enable_test_input();
        viper::log!("kbm            TEST INPUT ON (injected keys accepted; not for play), block published={published}");
    }

    if prompts_enabled {
        // SAFETY: `base..base + size` is the mapped Scarlett 1.0.2.1 game image.
        if let Err(e) = unsafe { kbm_prompts::install(base, size) } {
            viper::log!("kbm prompts    not installed: {e}");
        }
    } else {
        viper::log!("kbm prompts    disabled");
    }
}

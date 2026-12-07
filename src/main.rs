//! sigmaos-zen-browser — SigmaOS Zen Browser workspace/theme CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_zen_browser::ZenProfile`.
//! Profiles persist as JSON under `$XDG_STATE_HOME/sigmaos/zen-browser.json`.

use sigmaos_zen_browser::{SidebarPosition, ZenProfile, ZenWorkspace};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/zen-browser.json")
}

fn load() -> Vec<ZenProfile> {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(v) = serde_json::from_str::<Vec<ZenProfile>>(&text) {
            return v;
        }
    }
    vec![ZenProfile::default()]
}

fn save(profiles: &[ZenProfile]) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn find<'a>(profiles: &'a mut [ZenProfile], name: &str) -> Result<&'a mut ZenProfile, String> {
    profiles
        .iter_mut()
        .find(|p| p.profile_name == name)
        .ok_or_else(|| format!("profile '{name}' not found"))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-zen-browser <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                              list profiles");
    eprintln!("  show <profile>                    show profile details");
    eprintln!("  workspace <profile> <id> <name> <icon> [url...]   add/update a workspace");
    eprintln!("  pin <profile> <ws-id> <url>       pin a URL to a workspace");
    eprintln!("  theme <profile> <accent> [compact|full] [left|right] [opaque|transparent]");
    eprintln!("  split <profile> <on|off>          toggle split view");
    eprintln!("  export <profile>                  export workspaces JSON");
    eprintln!("  args <profile>                    build launch arguments");
    eprintln!("  validate <profile>                validate profile");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut profiles = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "list" => {
                for p in &profiles {
                    println!(
                        "{} ({} workspaces, split={})",
                        p.profile_name,
                        p.workspaces.len(),
                        p.split_view_enabled
                    );
                }
            }
            "show" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zen-browser show <profile>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.profile_name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                println!("profile: {}", p.profile_name);
                println!("split_view: {}", p.split_view_enabled);
                println!(
                    "theme: accent={} compact={} sidebar={:?} transparent={}",
                    p.theme.accent_color,
                    p.theme.compact_mode,
                    p.theme.sidebar_position,
                    p.theme.transparency
                );
                for ws in &p.workspaces {
                    println!(
                        "  [{}] {} ({}): {} pinned",
                        ws.id,
                        ws.name,
                        ws.icon,
                        ws.pinned_urls.len()
                    );
                }
            }
            "workspace" => {
                if args.len() < 5 {
                    return Err("usage: sigmaos-zen-browser workspace <profile> <id> <name> <icon> [url...]".into());
                }
                let p = find(&mut profiles, &args[1])?;
                let ws = ZenWorkspace {
                    id: args[2].clone(),
                    name: args[3].clone(),
                    icon: args[4].clone(),
                    pinned_urls: args[5..].to_vec(),
                };
                if let Some(existing) = p.workspaces.iter_mut().find(|w| w.id == ws.id) {
                    *existing = ws;
                } else {
                    p.workspaces.push(ws);
                }
                p.validate().map_err(|e| e.to_string())?;
                save(&profiles)?;
                println!("workspace '{}' updated", args[2]);
            }
            "pin" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-zen-browser pin <profile> <ws-id> <url>".into());
                }
                if !(args[3].starts_with("http://") || args[3].starts_with("https://")) {
                    return Err("pinned URL must start with http:// or https://".into());
                }
                let p = find(&mut profiles, &args[1])?;
                let ws = p
                    .workspaces
                    .iter_mut()
                    .find(|w| w.id == args[2])
                    .ok_or_else(|| format!("workspace '{}' not found", args[2]))?;
                if !ws.pinned_urls.contains(&args[3]) {
                    ws.pinned_urls.push(args[3].clone());
                }
                save(&profiles)?;
                println!("pinned {} to {}", args[3], args[2]);
            }
            "theme" => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-zen-browser theme <profile> <accent> [compact|full] [left|right] [opaque|transparent]".into());
                }
                let p = find(&mut profiles, &args[1])?;
                p.theme.accent_color = args[2].clone();
                if let Some(m) = args.get(3) {
                    p.theme.compact_mode = match m.as_str() {
                        "compact" => true,
                        "full" => false,
                        other => return Err(format!("invalid mode '{other}'")),
                    };
                }
                if let Some(s) = args.get(4) {
                    p.theme.sidebar_position = match s.as_str() {
                        "left" => SidebarPosition::Left,
                        "right" => SidebarPosition::Right,
                        other => return Err(format!("invalid sidebar '{other}'")),
                    };
                }
                if let Some(t) = args.get(5) {
                    p.theme.transparency = match t.as_str() {
                        "transparent" => true,
                        "opaque" => false,
                        other => return Err(format!("invalid transparency '{other}'")),
                    };
                }
                save(&profiles)?;
                println!("theme updated for {}", args[1]);
            }
            "split" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-zen-browser split <profile> <on|off>".into());
                }
                let on = match args[2].as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("invalid value '{other}'")),
                };
                let p = find(&mut profiles, &args[1])?;
                p.split_view_enabled = on;
                save(&profiles)?;
                println!("split_view={} for {}", on, args[1]);
            }
            "export" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zen-browser export <profile>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.profile_name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                println!("{}", p.export_workspaces_json().map_err(|e| e.to_string())?);
            }
            "args" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zen-browser args <profile>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.profile_name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                println!("{}", p.build_launch_args().join(" "));
            }
            "validate" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zen-browser validate <profile>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.profile_name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                p.validate().map_err(|e| e.to_string())?;
                println!("valid");
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-zen-browser: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}

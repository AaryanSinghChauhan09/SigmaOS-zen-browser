# SigmaOS-zen-browser

Zen Browser workspace, theme, and profile integration in Rust for SigmaOS.

## Features

- Multi-workspace organization with pinned URLs and container colors
- Compact mode and sidebar layout configuration (`Left` / `Right`)
- Workspace validation (duplicate IDs, URL scheme validation)
- JSON workspace export and launch argument builder

## Usage

```sh
usage: sigmaos-zen-browser <command> [args]
commands:
  list                              list profiles
  show <profile>                    show profile details
  workspace <profile> <id> <name> <icon> [url...]   add/update a workspace
  pin <profile> <ws-id> <url>       pin a URL to a workspace
  theme <profile> <accent> [compact|full] [left|right] [opaque|transparent]
  split <profile> <on|off>          toggle split view
  export <profile>                  export workspaces JSON
  args <profile>                    build launch arguments
  validate <profile>                validate profile
```

## License

GPL-3.0-or-later

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-brave](https://github.com/AaryanSinghChauhan09/SigmaOS-brave) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](https://github.com/AaryanSinghChauhan09/SigmaOS-chromium) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](https://github.com/AaryanSinghChauhan09/SigmaOS-firefox) — Firefox profile and extension manager in Rust
- [SigmaOS-librewolf](https://github.com/AaryanSinghChauhan09/SigmaOS-librewolf) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-waterfox](https://github.com/AaryanSinghChauhan09/SigmaOS-waterfox) — Waterfox hardened profile manager in Rust

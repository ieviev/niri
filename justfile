default:
    @just --list

check:
    nix develop --command cargo check -p niri

clippy:
    nix develop --command cargo clippy -p niri --all-targets

fmt:
    nix develop --command cargo fmt

test *args:
    nix develop --command cargo test -p niri --lib {{args}}

vt:
    test -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}" || { echo 'run from a bare VT, not inside a session' >&2; exit 1; }
    nix develop --command cargo run -p niri

# winvd 0.0.49, with one fix

A copy of [winvd 0.0.49](https://crates.io/crates/winvd/0.0.49) (MIT, see LICENSE.txt). One thing is different, and `listener.rs`
line 142 names a lifetime to quiet a compiler warning.

`is_window_on_current_desktop`, `is_view_pinned` and `is_app_pinned` gave Windows a 1-byte `bool` to put its answer in.
Windows writes a 4-byte `BOOL`, so each call overwrote 3 bytes of something else on the stack. Whether AutoPin then
crashed depended on how the compiler had arranged that build. They now pass a `BOOL`.

Drop this copy, and `[patch.crates-io]` in the root Cargo.toml, once a winvd release has the fix.

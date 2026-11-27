# ChiralCraft on WebOS

ChiralCraft is queued after the existing WebOS launcher and integration work.
The WebOS integration branch starts from upstream commit
`53563af2f8498fc0bb47300087e32f4f5b30ba21`. Upstream tracks
[nosidak/chiralcraft](https://github.com/nosidak/chiralcraft). WebOS work lives
in the [CC-David-CC fork](https://github.com/CC-David-CC/chiralcraft).

## Source and build baseline

The workspace provides a Rust desktop editor, a CLI, and a stdio tool server.
The desktop entrance is `crates/chiralcraft-app/src/main.rs`, which calls
`eframe::run_native`. Upstream CI runs `cargo test --workspace` and
`cargo build -p chiralcraft-app --release` with Linux GUI dependencies.
Browser startup, phone layout, and WebOS storage are integration work.

## Qualification and release

1. Run upstream's source checks and verify the native editor on an isolated
   build. Evaluate an eframe browser target and inventory which storage,
   clipboard, and native dialog calls need browser handling.
2. Integrate the browser editor with the existing WebOS Files permissions.
   Use a small structure-drawing fixture to verify edits, an editable save,
   reopen, and a format-preserving second save. Verify a supported export and
   its reopened content. Exercise both guest and signed-in file ownership.
3. Run the basic editing and file cycle on the physical Galaxy S10+ and
   verify the fuller workflow in desktop Chromium. Check the touch tablet
   layout, keyboard, scrolling, and access to Save and Close. Capture the
   physical-phone evidence in this repository.
4. Publish the corresponding AGPL source and notices for the served build.
   Record the exact component and viewer pins and the tested rollback. Verify
   the hosted paths and replay the normal workflow on ksu.codes.

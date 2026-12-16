# Hosted project view

A file opened through the WebOS bridge starts in Show Document mode. The editor measures the drawing area after accounting for the studio dock, rulers, borders and scroll bars. The zoom limits remain 40% and 400% in this mode, so very large sheets or small windows may still require scrolling. A blank new tab retains its initial scale.

## Regression checks

Run the standalone tests from the source root, writing the test binary to a temporary directory.

```sh
out=$(mktemp -d)
rustc --edition 2021 --test crates/chiralcraft-app/src/hosted_view.rs -o "$out/view-test"
"$out/view-test"
```

In a browser, open a CDXML file with a drawing near the page center. Verify the drawing appears without pressing F6. Minimize, restore, tile beside Files and maximize. Confirm the drawing remains visible and the document frame recovers its former size. Zoom in, pan, then change the window size. Check that zoom stays manual and the scroll position remains within the new page limits. F6 or View → Show Document should restore automatic fitting. Repeat after opening a different drawing in another document tab.

## Save As and project identity

The editor used to keep the original name in the drawing window after WebOS saved a project under a new name. The Save As acknowledgement now associates a filename with the tab only if the tab, snapshot token and XML still match. If the document changed during a save, keep the new edits unsaved. The display name stays separate from the document name written into XML. Run `node --test webos/editor.test.mjs` to check valid, stale, repeated and malformed acknowledgements.

## Page dimensions

Saving a 612 × 792 point drawing used to change its page to 540 × 719.75 points. Page Setup and the viewer now read the same bounds as the serializer. Changing the orientation of an imported page keeps its origin. See [single-page bounds](PAGE-BOUNDS.md) for the round-trip tests and remaining limitations.

When testing, compare the page box, bond order and atom positions in both exports. Open the saved copy through Files and verify that the inner editor caption, outer WebOS title and saved filename agree. Use an original file that can be discarded after testing. Separate page elements are still flattened.

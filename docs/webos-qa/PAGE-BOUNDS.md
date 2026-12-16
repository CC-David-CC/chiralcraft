# Single-page CDXML bounds

The hosted inspection in PROJECT-VIEW.md describes the original page-size defect. The document crate now carries valid page bounds through the interactive scene. This change applies to CDXML. Other formats, printing and the browser view require separate verification.

## Scope

A single direct child page of the CDXML root can specify a BoundingBox of four numbers in points, ordered left, top, right, bottom. The document retains the origin, including negative coordinates. Reading and saving never translate drawing coordinates to fit a new origin. Numeric formatting can change on export.

A valid root BoundingBox is stored independently. The document never derives page dimensions from the root. During an explicit page resize the root follows the page only if the old boxes were equal. A distinct root box remains unchanged.

WidthPages and HeightPages are the existing print sheet counts on a single page. They stay separate from the bounding box. Multiple page elements continue to use the editor’s existing flattened scene. The serializer cannot preserve their separate content or page dimensions. Retain the original when working with multiple pages.

Coordinates must fit the editor’s signed 16.16 point range. Both extents must be at least 1/65536 of a point. Missing, nonfinite, reversed, out-of-range, degenerate and ambiguous page bounds use the previous 540 × 719.75 point fallback. Oversized XML-only coordinate ranges remain unsupported by this change.

## Page setup and history

`InteractiveDocument::imported_page_bounds()` returns the current explicit bounds, including changes made by Page Setup. It returns `None` when the editor falls back to its default. `set_page_bounds([left, top, right, bottom])` returns true and records a Page Setup transaction only for a valid change. The editor can retain an existing origin by adding the desired width and height to the current left and top. Invalid changes and identical sizes leave the dirty flag and undo history untouched. A new scene field, `page_layout`, is defaultable for callers constructing scenes.

Run `cargo test --locked --offline -p chiralcraft-doc --lib page_tests` for custom sizes, edits, nonzero origins, page metadata, malformed inputs and undo, redo, save and revert behavior. Browser checks should compare the original, Save As output and a reopened copy, including the positions of individual drawing elements.

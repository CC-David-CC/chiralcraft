//! Files access for the same eframe editor used on the native desktop.
use super::{CdxmlDocument, ChiralCraftApp, InteractiveDocument, OpenDocTab};
use std::cell::Cell;
use wasm_bindgen::prelude::*;
thread_local! {
    static RUNNER: eframe::WebRunner = eframe::WebRunner::new();
    static REQUEST: Cell<&'static str> = const { Cell::new("") };
    static NEXT_ID: Cell<u32> = const { Cell::new(1) };
}
pub fn compact_viewport() -> bool {
    web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .is_some_and(|width| width < 580.0)
}

pub fn next_id() -> u32 { NEXT_ID.with(|n| n.replace(n.get() + 1)) }
pub fn request(action: &'static str) { REQUEST.with(|r| r.set(action)); }

fn with_app<T>(f: impl FnOnce(&mut ChiralCraftApp) -> T) -> Result<T, JsValue> {
    RUNNER.with(|r| r.app_mut::<ChiralCraftApp>().map(|mut app| f(&mut app)))
        .ok_or_else(|| JsValue::from_str("ChiralCraft is unavailable."))
}

#[wasm_bindgen]
pub async fn start_editor(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    let runner = RUNNER.with(Clone::clone);
    runner.start(canvas, Default::default(), Box::new(|_| {
        let mut app = ChiralCraftApp::new();
        if compact_viewport() {
            app.show_right_dock = false;
        }
        Ok(Box::new(app))
    })).await
}
#[wasm_bindgen]
pub fn project_identity() -> Result<u32, JsValue> { with_app(|a| a.tab().web_id) }
#[wasm_bindgen]
pub fn project_dirty() -> Result<bool, JsValue> { with_app(|a| a.doc().is_dirty()) }
#[wasm_bindgen]
pub fn workspace_dirty() -> Result<bool, JsValue> { with_app(|a| a.tabs.iter().any(|tab| tab.doc.is_dirty())) }
#[wasm_bindgen]
pub fn take_file_request() -> String { REQUEST.with(|r| r.replace("")).to_string() }
#[wasm_bindgen]
pub fn open_cdxml(name: &str, text: &str) -> Result<(), JsValue> {
    let parsed = CdxmlDocument::parse(text).map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
    let mut doc = InteractiveDocument::from_cdxml(&parsed);
    doc.name = name.to_string();
    with_app(|a| {
        let index = a.tabs.len();
        a.tabs.push(OpenDocTab::new_at(doc, index));
        a.active_tab = index;
        a.sanitize_state();
    })
}
#[wasm_bindgen]
pub fn project_xml() -> Result<String, JsValue> { with_app(|a| a.doc().to_cdxml().to_xml_string()) }
#[wasm_bindgen]
pub fn project_saved() -> Result<(), JsValue> { with_app(|a| a.doc_mut().save()) }
#[wasm_bindgen]
pub fn export_svg() -> Result<String, JsValue> {
    with_app(|a| a.doc().to_svg_styled(true, false, 0.45, 3.6))
}

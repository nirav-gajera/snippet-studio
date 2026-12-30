use base64::{Engine as _, engine::general_purpose::STANDARD};
use leptos::{ev, leptos_dom::helpers::window_event_listener, prelude::*};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

const STARTER: &str = "pub async fn share(snippet: Snippet) -> Result<Image> {\n    let formatted = format_code(&snippet.source)?;\n    let artwork = render_artwork(formatted, snippet.style)?;\n    let image = export_png(artwork).await?;\n    notify_ready(&snippet.title).await?;\n    Ok(image)\n}\n\nasync fn notify_ready(title: &str) -> Result<()> {\n    tracing::info!(snippet = title, \"snippet export ready\");\n    Ok(())\n}";

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Code,
    Preview,
    Style,
}
#[derive(Clone, Copy, PartialEq)]
enum Preset {
    Team,
    Tutorial,
}
#[derive(Clone, Copy, PartialEq)]
enum Background {
    None,
    Aurora,
    Sunset,
    Ocean,
    Lavender,
    Paper,
}

#[derive(Clone, Copy, PartialEq)]
enum FooterPlatform {
    Github,
    Linkedin,
    Website,
    None,
}

impl FooterPlatform {
    fn from_value(value: &str) -> Self {
        match value {
            "linkedin" => Self::Linkedin,
            "website" => Self::Website,
            "none" => Self::None,
            _ => Self::Github,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Linkedin => "linkedin",
            Self::Website => "website",
            Self::None => "none",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Github => "GitHub",
            Self::Linkedin => "LinkedIn",
            Self::Website => "Website",
            Self::None => "No icon",
        }
    }
}

fn footer_icon_data(platform: FooterPlatform) -> Option<String> {
    let bytes = match platform {
        FooterPlatform::Github => include_bytes!("../../docs/github-icon.png").as_slice(),
        FooterPlatform::Linkedin => include_bytes!("../../docs/linkedin-icon.png").as_slice(),
        FooterPlatform::Website => include_bytes!("../../docs/browser-icon.png").as_slice(),
        FooterPlatform::None => return None,
    };
    Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

fn footer_asset_data(platform: FooterPlatform) -> String {
    match platform {
        FooterPlatform::Github => format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../../docs/github-icon.png"))
        ),
        FooterPlatform::Linkedin => format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../../docs/linkedin-icon.png"))
        ),
        FooterPlatform::Website => format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../../docs/browser-icon.png"))
        ),
        FooterPlatform::None => format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../../docs/none-icon.png"))
        ),
    }
}

#[derive(Clone, PartialEq)]
struct Settings {
    card: String,
    stage: Background,
    padding: u32,
    font_size: u32,
    line_numbers: bool,
    scale: u32,
}

impl Settings {
    fn team() -> Self {
        Self {
            card: "#29253b".into(),
            stage: Background::Aurora,
            padding: 36,
            font_size: 15,
            line_numbers: false,
            scale: 2,
        }
    }
    fn tutorial() -> Self {
        Self {
            card: "#f1ede6".into(),
            stage: Background::Paper,
            padding: 52,
            font_size: 16,
            line_numbers: true,
            scale: 2,
        }
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    mount_to_body(Studio);
}

fn load_draft() -> Option<serde_json::Value> {
    let storage = web_sys::window()?.local_storage().ok()??;
    let raw = storage.get_item("snippet-studio-draft").ok()??;
    serde_json::from_str(&raw).ok()
}

fn load_layout() -> (bool, u32) {
    let Some(storage) = web_sys::window()
        .and_then(|window| window.local_storage().ok())
        .flatten()
    else {
        return (false, 345);
    };
    let Some(raw) = storage.get_item("snippet-studio-layout").ok().flatten() else {
        return (false, 345);
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return (false, 345);
    };
    let collapsed = value
        .get("collapsed")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let width = value
        .get("width")
        .and_then(|value| value.as_u64())
        .map(|value| value as u32)
        .unwrap_or(345)
        .clamp(200, 480);
    (collapsed, width)
}

fn save_layout(collapsed: bool, width: u32) {
    if let Some(storage) = web_sys::window()
        .and_then(|window| window.local_storage().ok())
        .flatten()
    {
        let value = serde_json::json!({"collapsed": collapsed, "width": width});
        let _ = storage.set_item("snippet-studio-layout", &value.to_string());
    }
}

fn clamp_layout_width(width: i32) -> u32 {
    let available_max = web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .map(|width| ((width as i32) - 280 - 360).max(200) as u32)
        .unwrap_or(480)
        .min(480);
    (width.max(200) as u32).min(available_max)
}

fn settings_json(settings: &Settings) -> serde_json::Value {
    serde_json::json!({ "card": settings.card, "stage": background_name(settings.stage), "padding": settings.padding, "font_size": settings.font_size, "line_numbers": settings.line_numbers, "scale": settings.scale })
}

fn settings_from_draft(draft: Option<&serde_json::Value>, key: &str, fallback: Settings) -> Settings {
    let Some(value) = draft.and_then(|value| value.get(key)) else {
        return fallback;
    };
    let mut settings = fallback;
    if let Some(card) = value.get("card").and_then(|value| value.as_str()) {
        settings.card = card.to_string();
    }
    if let Some(stage) = value.get("stage").and_then(|value| value.as_str()) {
        settings.stage = background_value(stage);
    }
    if let Some(padding) = value.get("padding").and_then(|value| value.as_u64()) {
        settings.padding = padding as u32;
    }
    if let Some(font_size) = value.get("font_size").and_then(|value| value.as_u64()) {
        settings.font_size = font_size as u32;
    }
    if let Some(line_numbers) = value.get("line_numbers").and_then(|value| value.as_bool()) {
        settings.line_numbers = line_numbers;
    }
    if let Some(scale) = value.get("scale").and_then(|value| value.as_u64()) {
        settings.scale = scale as u32;
    }
    settings
}

#[component]
fn FooterPlatformPicker(
    platform: ReadSignal<FooterPlatform>,
    set_platform: WriteSignal<FooterPlatform>,
) -> impl IntoView {
    let (open, set_open) = signal(false);
    let options = [
        FooterPlatform::Github,
        FooterPlatform::Linkedin,
        FooterPlatform::Website,
        FooterPlatform::None,
    ];

    view! {
        <div class="footer-platform-picker">
            <button class="footer-platform-trigger" type="button" aria-label="Choose footer platform" title="Choose footer platform" aria-haspopup="menu" on:click=move |_| set_open.update(|value| *value = !*value)>
                <img src=move || footer_asset_data(platform.get()) alt=move || platform.get().label() />
            </button>
            {move || if open.get() {
                Some(view! {
                    <div class="footer-platform-menu" role="menu">
                        {options.into_iter().map(|option| view! {
                            <button class="footer-platform-option" type="button" role="menuitem" aria-label=option.label() title=option.label() on:click=move |_| { set_platform.set(option); set_open.set(false); }>
                                <img src=footer_asset_data(option) alt="" aria-hidden="true" />
                                <span>{option.label()}</span>
                            </button>
                        }).collect_view()}
                    </div>
                })
            } else { None }}
        </div>
    }
}

#[component]
fn Studio() -> impl IntoView {
    let draft = load_draft();
    let restored = draft.is_some();
    let draft_text = |key: &str, fallback: &str| {
        draft
            .as_ref()
            .and_then(|value| value.get(key))
            .and_then(|value| value.as_str())
            .unwrap_or(fallback)
            .to_string()
    };
    let (code, set_code) = signal(draft_text("code", STARTER));
    let (title, set_title) = signal(draft_text("title", "share.rs"));
    let (language, set_language) = signal(draft_text("language", "Rust"));
    let footer_platform = draft
        .as_ref()
        .and_then(|value| value.get("footerPlatform"))
        .and_then(|value| value.as_str())
        .map(FooterPlatform::from_value)
        .unwrap_or(FooterPlatform::Github);
    let footer_text = draft
        .as_ref()
        .and_then(|value| value.get("footerText"))
        .and_then(|value| value.as_str())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| "snippet studio".into());
    let (footer_platform, set_footer_platform) = signal(footer_platform);
    let (footer_text, set_footer_text) = signal(footer_text);
    let (preset, set_preset) = signal(
        match draft
            .as_ref()
            .and_then(|value| value.get("preset"))
            .and_then(|value| value.as_str())
        {
            Some("tutorial") => Preset::Tutorial,
            _ => Preset::Team,
        },
    );
    let (compare, set_compare) = signal(
        draft
            .as_ref()
            .and_then(|value| value.get("compare"))
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
    );
    let (left, set_left) = signal(settings_from_draft(draft.as_ref(), "left", Settings::team()));
    let (right, set_right) = signal(settings_from_draft(draft.as_ref(), "right", Settings::tutorial()));
    let (compare_side, set_compare_side) = signal(
        draft
            .as_ref()
            .and_then(|value| value.get("compare_side"))
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
    );
    let (tab, set_tab) = signal(Tab::Code);
    let (initial_collapsed, initial_width) = load_layout();
    let (source_collapsed, set_source_collapsed) = signal(initial_collapsed);
    let (source_width, set_source_width) = signal(initial_width);
    let (last_source_width, set_last_source_width) = signal(initial_width);
    let (dragging_source, set_dragging_source) = signal(false);
    let (drag_start_x, set_drag_start_x) = signal(0i32);
    let (drag_start_width, set_drag_start_width) = signal(initial_width);

    let move_listener = window_event_listener(ev::pointermove, move |event| {
        if !dragging_source.get() {
            return;
        }
        let next = clamp_layout_width(drag_start_width.get() as i32 + event.client_x() - drag_start_x.get());
        set_source_width.set(next);
        set_last_source_width.set(next);
        save_layout(false, next);
    });
    let up_listener = window_event_listener(ev::pointerup, move |_| {
        if dragging_source.get() {
            set_dragging_source.set(false);
            save_layout(false, source_width.get());
        }
    });
    on_cleanup(move || {
        move_listener.remove();
        up_listener.remove();
    });
    let (notice, set_notice) = signal(if restored {
        "Draft restored from this browser".to_string()
    } else {
        "Ready".to_string()
    });
    let (copy_label, set_copy_label) = signal("Copy code".to_string());
    let (save_label, set_save_label) = signal("Save draft".to_string());
    let (format_preview, set_format_preview) = signal(Option::<String>::None);

    let selected = move || {
        if compare.get() && compare_side.get() {
            right.get()
        } else {
            left.get()
        }
    };
    let update_selected = move |next: Settings| {
        if compare.get() && compare_side.get() {
            set_right.set(next);
        } else {
            set_left.set(next);
        }
    };
    let choose = move |value: Preset| {
        if compare.get() && compare_side.get() {
            set_right.set(match value {
                Preset::Team => Settings::team(),
                Preset::Tutorial => Settings::tutorial(),
            });
        } else {
            set_preset.set(value);
            set_left.set(match value {
                Preset::Team => Settings::team(),
                Preset::Tutorial => Settings::tutorial(),
            });
        }
    };
    let format = move |_| {
        let value = rust_format(&code.get(), &language.get());
        if value == code.get() {
            set_notice.set("Already formatted".into());
        } else {
            set_format_preview.set(Some(value));
            set_notice.set("Review the Rust formatting preview".into());
        }
    };
    let apply = move |_| {
        if let Some(value) = format_preview.get() {
            set_code.set(value);
        }
        set_format_preview.set(None);
        set_notice.set("Formatting applied".into());
    };
    let save = move |_| {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
            let state = serde_json::json!({"code":code.get(),"title":title.get(),"language":language.get(),"footerPlatform":footer_platform.get().value(),"footerText":footer_text.get(),"preset":if preset.get() == Preset::Tutorial { "tutorial" } else { "team" },"compare":compare.get(),"compare_side":compare_side.get(),"left":settings_json(&left.get()),"right":settings_json(&right.get())});
            let _ = storage.set_item("snippet-studio-draft", &state.to_string());
            set_save_label.set("Saved!".into());
            set_notice.set("Draft saved in this browser".into());

            if let Some(window) = web_sys::window() {
                let reset = Closure::once(move || set_save_label.set("Save draft".into()));
                let _ =
                    window.set_timeout_with_callback_and_timeout_and_arguments_0(reset.as_ref().unchecked_ref(), 1600);
                reset.forget();
            }
        }
    };
    let copy = move |_| {
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&code.get());
            set_copy_label.set("Copied!".into());
            set_notice.set("Code copied".into());

            let reset = Closure::once(move || set_copy_label.set("Copy code".into()));
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(reset.as_ref().unchecked_ref(), 1600);
            reset.forget();
        }
    };
    let export = move |_| {
        export_png(
            &code.get(),
            &title.get(),
            &language.get(),
            &selected(),
            footer_platform.get(),
            &footer_text.get(),
        );
        set_notice.set("PNG export started".into());
    };
    let toggle_source = move |_| {
        if source_collapsed.get() {
            let width = clamp_layout_width(last_source_width.get() as i32);
            set_source_width.set(width);
            set_source_collapsed.set(false);
            save_layout(false, width);
        } else {
            let width = source_width.get();
            set_last_source_width.set(width);
            set_source_collapsed.set(true);
            save_layout(true, width);
        }
    };
    let begin_resize = move |event: web_sys::PointerEvent| {
        if source_collapsed.get() {
            return;
        }
        event.prevent_default();
        set_drag_start_x.set(event.client_x());
        set_drag_start_width.set(source_width.get());
        set_dragging_source.set(true);
    };
    let keyboard_resize = move |event: web_sys::KeyboardEvent| {
        let delta = match event.key().as_str() {
            "ArrowLeft" => -16,
            "ArrowRight" => 16,
            "Home" => 200 - source_width.get() as i32,
            "End" => 480 - source_width.get() as i32,
            _ => return,
        };
        event.prevent_default();
        let next = clamp_layout_width(source_width.get() as i32 + delta);
        set_source_width.set(next);
        set_last_source_width.set(next);
        save_layout(false, next);
    };

    view! {
        <div class="studio-shell">
            <header class="studio-topbar">
                <a href="/" class="brand"><span class="brand-mark">"S"</span>" snippet studio"</a>
                <div class="studio-actions"><button class="icon-button" aria-label="Toggle appearance">"◉"</button><button class="button button-quiet" on:click=save>{move || save_label.get()}</button><button class="button button-primary" on:click=export>"Export PNG ↗"</button></div>
            </header>
            <div class="studio-tabs"><button class:active=move || tab.get() == Tab::Code on:click=move |_| set_tab.set(Tab::Code)>"01 Code"</button><button class:active=move || tab.get() == Tab::Preview on:click=move |_| set_tab.set(Tab::Preview)>"02 Preview"</button><button class:active=move || tab.get() == Tab::Style on:click=move |_| set_tab.set(Tab::Style)>"03 Style"</button></div>
            <main class="studio-layout" class:source-collapsed=source_collapsed class:resizing-source=dragging_source style=move || format!("--source-width: {}px", if source_collapsed.get() { 44 } else { source_width.get() })>
                <div class="source-column" class:mobile-hidden=move || tab.get() != Tab::Code>
                    <aside class="source-panel panel" class:collapsed=source_collapsed>
                    <button class="panel-toggle" type="button" aria-label="Collapse source panel" title="Collapse source panel" on:click=toggle_source>"‹"</button>
                    <div class="panel-heading"><span>"Source"</span><span class="status-dot">"● Live"</span></div>
                    <div class="source-controls"><select prop:value=language on:change=move |ev| set_language.set(event_target_value(&ev))>{move || ["TypeScript","TSX","JavaScript","JSON","SQL","Rust","PHP","Plain text"].into_iter().map(|item| view! { <option value=item>{item}</option> }).collect_view()}</select><button on:click=format>"Format"</button></div>
                    <textarea prop:value=code on:input=move |ev| set_code.set(event_target_value(&ev).chars().take(30000).collect()) spellcheck="false" aria-label="Source code"></textarea>
                    {move || format_preview.get().map(|preview| view! { <div class="format-review"><strong>"Formatting preview"</strong><pre>{preview}</pre><div><button class="button button-primary" on:click=apply>"Apply"</button><button class="button button-outline" on:click=move |_| { set_format_preview.set(None); set_notice.set("Formatting cancelled".into()); }>"Cancel"</button></div></div> })}
                    <div class="cleanup"><small>"Paste cleanup"</small><label><input type="checkbox"/>" Markdown fences"</label><label><input type="checkbox"/>" Copied line numbers"</label></div><button class="text-link clear-button" on:click=move |_| set_code.set(String::new())>"Clear source"</button>
                    </aside>
                    {move || if source_collapsed.get() { Some(view! { <button class="source-expand" type="button" aria-label="Expand source panel" title="Expand source panel" on:click=toggle_source>"›"</button> }) } else { None }}
                </div>
                <div class="source-resizer" role="separator" tabindex="0" aria-label="Resize source panel" aria-orientation="vertical" aria-valuemin="200" aria-valuemax="480" aria-valuenow=move || source_width.get().to_string() on:pointerdown=begin_resize on:keydown=keyboard_resize>
                    <span class="resize-grip" aria-hidden="true">"⋮"</span>
                </div>
                <section class="stage-panel" class:mobile-hidden=move || tab.get() == Tab::Code>
                    <div class="stage-toolbar"><div><button class:selected=move || !compare.get() on:click=move |_| set_compare.set(false)>"Single"</button><button class:selected=compare on:click=move |_| set_compare.set(true)>"Compare"</button></div><span>{move || format!("{} × {} px", 920 * selected().scale, 260 + selected().padding * 2 + 84 + code.get().lines().count() as u32 * selected().font_size * 2)}</span><div><button>"Fit"</button><button>"100%"</button></div></div>
                    <div class="stage" class:compare-stage=compare style=move || format!("background-image:{};background-size:cover", background_css(selected().stage))>
                        <Preview title=title code=code language=language settings=left footer_platform=footer_platform footer_text=footer_text/>
                        {move || if compare.get() { Some(view! { <Preview title=title code=code language=language settings=right footer_platform=footer_platform footer_text=footer_text/> }) } else { None }}
                    </div>
                    <div class="template-drawer"><span>"Templates"</span><button class:chosen=move || preset.get() == Preset::Team on:click=move |_| choose(Preset::Team)>"Team Chat"</button><button class:chosen=move || preset.get() == Preset::Tutorial on:click=move |_| choose(Preset::Tutorial)>"Tutorial"</button></div>
                </section>
                <aside class="inspector panel" class:mobile-hidden=move || tab.get() != Tab::Style><span class="inspector-status">{notice}</span><div class="panel-heading"><span>"Presentation"</span></div>
                    <div class="inspector-section"><small>"Preset"</small><div class="preset-list"><button class:selected=move || preset.get() == Preset::Team on:click=move |_| choose(Preset::Team)>"Team Chat ↗"</button><button class:selected=move || preset.get() == Preset::Tutorial on:click=move |_| choose(Preset::Tutorial)>"Tutorial ↗"</button></div>{move || if compare.get() { Some(view! { <div class="compare-target"><small>"Editing comparison"</small><div class="preset-list"><button class:selected=move || !compare_side.get() on:click=move |_| set_compare_side.set(false)>"Left card 1"</button><button class:selected=compare_side on:click=move |_| set_compare_side.set(true)>"Right card 2"</button></div></div> }) } else { None }}</div>
                    <div class="inspector-section"><small>"Canvas"</small><label>"Filename"<input class="inspector-text" prop:value=title on:input=move |ev| set_title.set(event_target_value(&ev))/></label><label>"Background"<input type="color" prop:value=move || selected().card on:input=move |ev| { let mut next=selected(); next.card=event_target_value(&ev); update_selected(next); }/></label><label>"Artwork background"<select prop:value=move || background_name(selected().stage) on:change=move |ev| { let mut next=selected(); next.stage=background_value(&event_target_value(&ev)); update_selected(next); }>{move || ["none","aurora","sunset","ocean","lavender","paper"].into_iter().map(|item| view! { <option value=item>{item}</option> }).collect_view()}</select></label><label>"Padding"<input type="range" min="20" max="80" prop:value=move || selected().padding.to_string() on:input=move |ev| { let mut next=selected(); next.padding=event_target_value(&ev).parse().unwrap_or(36); update_selected(next); }/></label><label>"Output scale"<select prop:value=move || selected().scale.to_string() on:change=move |ev| { let mut next=selected(); next.scale=event_target_value(&ev).parse().unwrap_or(2); update_selected(next); }><option value="1">"1×"</option><option value="2">"2× Retina"</option><option value="3">"3×"</option></select></label></div>
                     <div class="inspector-section"><small>"Footer branding"</small><div class="footer-branding-group"><FooterPlatformPicker platform=footer_platform set_platform=set_footer_platform/><input class="footer-branding-text" prop:value=footer_text placeholder="snippet studio" aria-label="Footer branding text" on:input=move |ev| set_footer_text.set(event_target_value(&ev))/></div><small class="control-hint">"Choose an icon independently, or leave both fields empty."</small></div>
                     <div class="inspector-section"><small>"Code"</small><label>"Font size"<input type="range" min="12" max="22" prop:value=move || selected().font_size.to_string() on:input=move |ev| { let mut next=selected(); next.font_size=event_target_value(&ev).parse().unwrap_or(15); update_selected(next); }/></label><label>"Line numbers"<input type="checkbox" prop:checked=move || selected().line_numbers on:change=move |_| { let mut next=selected(); next.line_numbers=!next.line_numbers; update_selected(next); }/></label></div>
                    <div class="export-summary"><small>"Actions"</small><button class="button button-primary" on:click=export>"Download PNG ↓"</button><button class="button button-outline" on:click=copy>{move || copy_label.get()}</button></div>
                </aside>
            </main>
        </div>
    }
}

#[component]
fn Preview(
    title: ReadSignal<String>,
    code: ReadSignal<String>,
    language: ReadSignal<String>,
    settings: ReadSignal<Settings>,
    footer_platform: ReadSignal<FooterPlatform>,
    footer_text: ReadSignal<String>,
) -> impl IntoView {
    view! {
        <article class="preview-frame">
            <div class="preview-art" style=move || format!("background:{};padding:{}px;font-size:{}px;color:{};box-shadow:0 20px 50px #0008", settings.get().card, settings.get().padding, settings.get().font_size, if settings.get().card == "#f1ede6" { "#26232d" } else { "#f5f2ff" })>
                <div class="preview-header"><span class="window-dots"><i></i><i></i><i></i></span><span>{title}</span><span>"..."</span></div>
                <pre inner_html=move || highlighted(&code.get(), &language.get(), settings.get().line_numbers, if settings.get().card == "#f1ede6" { "#26232d" } else { "#f5f2ff" })></pre>
                <div class="preview-footer"><span class="preview-branding" inner_html=move || footer_markup(footer_platform.get(), &footer_text.get())></span><span>{move || language.get().to_lowercase()}</span></div>
            </div>
        </article>
    }
}

fn footer_markup(platform: FooterPlatform, text: &str) -> String {
    let icon = footer_icon_data(platform);
    let text = escape(text);
    match (icon.is_none(), text.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("<span class=\"footer-branding-label\">{}</span>", text),
        (false, true) => format!(
            "<img class=\"footer-platform-icon\" src=\"{}\" alt=\"{}\" title=\"{}\" />",
            icon.unwrap(),
            platform.label(),
            platform.label()
        ),
        (false, false) => format!(
            "<img class=\"footer-platform-icon\" src=\"{}\" alt=\"{}\" title=\"{}\" /><span class=\"footer-branding-label\">{}</span>",
            icon.unwrap(),
            platform.label(),
            platform.label(),
            text
        ),
    }
}

fn highlighted(code: &str, language: &str, numbers: bool, default: &'static str) -> String {
    code.lines()
        .enumerate()
        .map(|(i, line)| {
            format!(
                "<span class=\"preview-line\">{}<span>{}</span></span>",
                if numbers {
                    format!("<span class=\"line-number\">{:02}</span>", i + 1)
                } else {
                    String::new()
                },
                highlight_line(line, language, default)
            )
        })
        .collect::<Vec<_>>()
        .join("")
}
fn keyword_set(language: &str) -> &'static str {
    match language {
        "Rust" => "pub async fn let mut Result Ok impl struct enum match use mod trait return Self",
        "JavaScript" | "TypeScript" | "TSX" => {
            "const let function return async await import export interface type new true false null typeof"
        }
        "JSON" => "true false null",
        "SQL" => "SELECT FROM WHERE INSERT UPDATE DELETE JOIN AS GROUP ORDER BY LIMIT",
        "PHP" => "function return public class namespace use",
        _ => "true false null",
    }
}
fn token_color(token: &str, language: &str, default: &'static str) -> &'static str {
    if token.trim().is_empty() {
        return default;
    }
    if token.starts_with("//") || token.starts_with("/*") {
        return "#7f8494";
    }
    if token.starts_with('"') || token.starts_with('\'') || token.starts_with('`') {
        return "#c3e88d";
    }
    if token.chars().next().is_some_and(|character| character.is_ascii_digit()) {
        return "#f78c6c";
    }
    if keyword_set(language)
        .split_whitespace()
        .any(|key| key.eq_ignore_ascii_case(token))
    {
        return match language {
            "Rust" | "PHP" => "#c792ea",
            "JavaScript" | "TypeScript" | "TSX" => "#ff79c6",
            "SQL" => "#82aaff",
            "JSON" => "#f78c6c",
            _ => "#7dd3fc",
        };
    }
    if token.chars().next().is_some_and(|character| character.is_uppercase()) {
        return "#82aaff";
    }
    if token
        .chars()
        .next()
        .is_some_and(|character| character.is_alphabetic() || character == '_' || character == '$')
    {
        return "#89ddff";
    }
    default
}
fn tokens(line: &str, language: &str, default: &'static str) -> Vec<(String, &'static str)> {
    let characters: Vec<char> = line.chars().collect();
    let mut result = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        let start = index;
        let current = characters[index];
        if current.is_whitespace() {
            while index < characters.len() && characters[index].is_whitespace() {
                index += 1;
            }
        } else if current == '/' && index + 1 < characters.len() && characters[index + 1] == '/' {
            index = characters.len();
        } else if current == '"' || current == '\'' || current == '`' {
            let quote = current;
            index += 1;
            while index < characters.len() {
                let escaped = index > start && characters[index - 1] == '\\';
                index += 1;
                if characters[index - 1] == quote && !escaped {
                    break;
                }
            }
        } else if current.is_alphanumeric() || current == '_' || current == '$' {
            while index < characters.len()
                && (characters[index].is_alphanumeric() || characters[index] == '_' || characters[index] == '$')
            {
                index += 1;
            }
        } else {
            index += 1;
        }
        let text: String = characters[start..index].iter().collect();
        let color = token_color(&text, language, default);
        result.push((text, color));
    }
    result
}
fn highlight_line(line: &str, language: &str, default: &'static str) -> String {
    tokens(line, language, default)
        .into_iter()
        .map(|(text, color)| format!("<span style=\"color:{}\">{}</span>", color, escape(&text)))
        .collect()
}
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn rust_format(code: &str, language: &str) -> String {
    if language == "JSON" {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(code) {
            return serde_json::to_string_pretty(&value).unwrap_or_else(|_| code.into());
        }
    }
    code.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
}
fn background_css(background: Background) -> &'static str {
    match background {
        Background::None => "#15141d",
        Background::Aurora => "linear-gradient(135deg,#34226f,#8c3d7b,#f09a67)",
        Background::Sunset => "linear-gradient(135deg,#4b1d4d,#d35d65,#f5b36b)",
        Background::Ocean => "linear-gradient(135deg,#102d4f,#176b83,#7ac9bc)",
        Background::Lavender => "linear-gradient(135deg,#30245f,#7763bd,#d9a9d1)",
        Background::Paper => "linear-gradient(135deg,#e8dfd2,#f6cdbb,#d8c3e8)",
    }
}
fn background_name(background: Background) -> &'static str {
    match background {
        Background::None => "none",
        Background::Aurora => "aurora",
        Background::Sunset => "sunset",
        Background::Ocean => "ocean",
        Background::Lavender => "lavender",
        Background::Paper => "paper",
    }
}
fn background_value(value: &str) -> Background {
    match value {
        "none" => Background::None,
        "sunset" => Background::Sunset,
        "ocean" => Background::Ocean,
        "lavender" => Background::Lavender,
        "paper" => Background::Paper,
        _ => Background::Aurora,
    }
}
fn export_png(
    code: &str,
    title: &str,
    language: &str,
    settings: &Settings,
    footer_platform: FooterPlatform,
    footer_text: &str,
) {
    let Some(icon_src) = footer_icon_data(footer_platform) else {
        render_export_png(code, title, language, settings, footer_platform, footer_text, None);
        return;
    };
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(element) = document.create_element("img") else {
        return;
    };
    let Ok(image) = element.dyn_into::<HtmlImageElement>() else {
        return;
    };
    let code = code.to_owned();
    let title = title.to_owned();
    let language = language.to_owned();
    let settings = settings.clone();
    let footer_text = footer_text.to_owned();
    let image_for_render = image.clone();
    let onload = Closure::once(move || {
        render_export_png(
            &code,
            &title,
            &language,
            &settings,
            footer_platform,
            &footer_text,
            Some(image_for_render),
        );
    });
    image.set_onload(Some(onload.as_ref().unchecked_ref()));
    image.set_src(&icon_src);
    onload.forget();
}

fn render_export_png(
    code: &str,
    title: &str,
    language: &str,
    settings: &Settings,
    footer_platform: FooterPlatform,
    footer_text: &str,
    icon_image: Option<HtmlImageElement>,
) {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let Ok(canvas) = document.create_element("canvas") else {
        return;
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let outer = if settings.stage == Background::None { 0 } else { 72 };
    let width = 920u32 + outer * 2;
    let content_width = width - settings.padding * 2 - outer * 2 - 64;
    let chars_per_line = (content_width / (settings.font_size.max(10) / 2 + 1)).max(18) as usize;
    let wrapped: Vec<String> = code
        .lines()
        .flat_map(|line| {
            if line.is_empty() {
                vec![String::new()]
            } else {
                line.chars()
                    .collect::<Vec<_>>()
                    .chunks(chars_per_line)
                    .map(|chunk| chunk.iter().collect())
                    .collect()
            }
        })
        .collect();
    let height = (settings.padding * 2 + 84 + wrapped.len() as u32 * settings.font_size * 2 + outer * 2).max(260);
    canvas.set_width(width * settings.scale);
    canvas.set_height(height * settings.scale);
    let Ok(Some(raw_context)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(context) = raw_context.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };
    let _ = context.scale(settings.scale as f64, settings.scale as f64);
    if settings.stage == Background::None {
        context.set_fill_style_str(&settings.card);
    } else {
        let gradient = context.create_linear_gradient(0.0, 0.0, width as f64, height as f64);
        let (first, second, third) = match settings.stage {
            Background::Aurora => ("#34226f", "#8c3d7b", "#f09a67"),
            Background::Sunset => ("#4b1d4d", "#d35d65", "#f5b36b"),
            Background::Ocean => ("#102d4f", "#176b83", "#7ac9bc"),
            Background::Lavender => ("#30245f", "#7763bd", "#d9a9d1"),
            Background::Paper => ("#e8dfd2", "#f6cdbb", "#d8c3e8"),
            Background::None => ("#15141d", "#15141d", "#15141d"),
        };
        let _ = gradient.add_color_stop(0.0, first);
        let _ = gradient.add_color_stop(0.5, second);
        let _ = gradient.add_color_stop(1.0, third);
        context.set_fill_style_canvas_gradient(&gradient);
    }
    context.fill_rect(0.0, 0.0, width as f64, height as f64);
    let x = (outer + settings.padding) as f64;
    let y = (outer + settings.padding + 42 + 28 + settings.font_size) as f64;
    context.set_shadow_color("#00000088");
    context.set_shadow_blur(28.0);
    context.set_shadow_offset_y(18.0);
    context.set_fill_style_str(&settings.card);
    let left = outer as f64;
    let top = outer as f64;
    let right = (width - outer) as f64;
    let bottom = (height - outer) as f64;
    let radius = 12.0;
    context.begin_path();
    context.move_to(left + radius, top);
    context.line_to(right - radius, top);
    let _ = context.arc_to(right, top, right, top + radius, radius);
    context.line_to(right, bottom - radius);
    let _ = context.arc_to(right, bottom, right - radius, bottom, radius);
    context.line_to(left + radius, bottom);
    let _ = context.arc_to(left, bottom, left, bottom - radius, radius);
    context.line_to(left, top + radius);
    let _ = context.arc_to(left, top, left + radius, top, radius);
    context.close_path();
    context.fill();
    context.set_shadow_blur(0.0);
    context.set_shadow_offset_y(0.0);
    let card_left = outer as f64;
    let card_top = outer as f64;
    let ink = if settings.card == "#f1ede6" {
        "#26232d"
    } else {
        "#f5f2ff"
    };
    let muted = if settings.card == "#f1ede6" {
        "#7c7485"
    } else {
        "#a9a1bb"
    };
    context.set_stroke_style_str(if settings.card == "#f1ede6" {
        "#dedce5"
    } else {
        "#ffffff13"
    });
    context.begin_path();
    context.move_to(
        card_left + settings.padding as f64,
        card_top + settings.padding as f64 + 42.0,
    );
    context.line_to(
        width as f64 - outer as f64 - settings.padding as f64,
        card_top + settings.padding as f64 + 42.0,
    );
    context.stroke();
    context.set_fill_style_str(muted);
    context.set_font("11px monospace");
    context.set_text_align("center");
    let _ = context.fill_text(title, width as f64 / 2.0, card_top + settings.padding as f64 + 25.0);
    let _ = context.fill_text(
        "⋯",
        width as f64 - outer as f64 - settings.padding as f64 - 18.0,
        card_top + settings.padding as f64 + 25.0,
    );
    context.set_text_align("left");
    context.set_fill_style_str("#f48375");
    context.begin_path();
    let _ = context.arc(
        card_left + settings.padding as f64 + 21.0,
        card_top + settings.padding as f64 + 21.0,
        3.5,
        0.0,
        std::f64::consts::TAU,
    );
    context.fill();
    context.set_fill_style_str("#f2bd6f");
    context.begin_path();
    let _ = context.arc(
        card_left + settings.padding as f64 + 33.0,
        card_top + settings.padding as f64 + 21.0,
        3.5,
        0.0,
        std::f64::consts::TAU,
    );
    context.fill();
    context.set_fill_style_str("#87c78b");
    context.begin_path();
    let _ = context.arc(
        card_left + settings.padding as f64 + 45.0,
        card_top + settings.padding as f64 + 21.0,
        3.5,
        0.0,
        std::f64::consts::TAU,
    );
    context.fill();
    context.set_fill_style_str(ink);
    context.set_font(&format!("{}px monospace", settings.font_size));
    for (index, line) in wrapped.iter().enumerate() {
        let label = if settings.line_numbers {
            format!("{:02}  {}", index + 1, line)
        } else {
            line.clone()
        };
        let line_y = y + index as f64 * settings.font_size as f64 * 2.0;
        let mut cursor = x;
        for (token, color) in tokens(&label, language, ink) {
            context.set_fill_style_str(color);
            let _ = context.fill_text(&token, cursor, line_y);
            cursor += context
                .measure_text(&token)
                .map(|metrics| metrics.width())
                .unwrap_or((token.chars().count() * settings.font_size as usize / 2) as f64);
        }
    }
    let footer_y = (height - outer - settings.padding / 2) as f64;
    context.set_stroke_style_str(if settings.card == "#f1ede6" {
        "#dedce5"
    } else {
        "#ffffff13"
    });
    context.begin_path();
    context.move_to(card_left + settings.padding as f64 - 1.0, footer_y - 25.0);
    context.line_to(
        width as f64 - outer as f64 - settings.padding as f64 + 1.0,
        footer_y - 25.0,
    );
    context.stroke();
    context.set_fill_style_str(muted);
    context.set_font(&format!(
        "{}px sans-serif",
        settings.font_size.saturating_sub(2).max(10)
    ));
    let branding = footer_markup(footer_platform, footer_text);
    if !branding.is_empty() {
        let icon_width = if icon_image.is_some() { 24.0 } else { 0.0 };
        if let Some(image) = icon_image.as_ref() {
            let icon_box = 20.0;
            let icon_size = 18.0;
            context.set_fill_style_str("#ffffff");
            context.begin_path();
            let _ = context.arc(
                x + icon_box / 2.0,
                footer_y - icon_box / 2.0 + 2.0,
                icon_box / 2.0,
                0.0,
                std::f64::consts::TAU,
            );
            context.fill();
            let _ = context.draw_image_with_html_image_element_and_dw_and_dh(
                image,
                x + 1.0,
                footer_y - icon_size + 1.0,
                icon_size,
                icon_size,
            );
        }
        context.set_fill_style_str(muted);
        context.set_font(&format!(
            "{}px sans-serif",
            settings.font_size.saturating_sub(2).max(10)
        ));
        let _ = context.fill_text(footer_text, x + icon_width, footer_y - 4.0);
    }
    context.set_text_align("right");
    let _ = context.fill_text(
        &language.to_lowercase(),
        width as f64 - outer as f64 - settings.padding as f64,
        footer_y - 4.0,
    );
    context.set_text_align("left");
    let Ok(url) = canvas.to_data_url_with_type("image/png") else {
        return;
    };
    let Ok(link) = document.create_element("a") else { return };
    let link: web_sys::HtmlAnchorElement = link.unchecked_into();
    link.set_href(&url);
    link.set_download(&format!("{}.png", title.trim_end_matches('.')));
    link.click();
}

use less_core::{LogLevel, Nav};
use rune::{AppSpec, Env, Runtime};

use crate::state::LessState;

const DT: f64 = 1.0 / 60.0;

fn runtime() -> Runtime<LessState> {
    runtime_at(1360.0, 860.0)
}

fn runtime_at(width: f32, height: f32) -> Runtime<LessState> {
    let spec = AppSpec {
        init: crate::state::demo_state,
        ..crate::app_spec()
    };
    let mut rt = rune::App::new(spec).headless_runtime((width, height), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn fill_logs(rt: &mut Runtime<LessState>, count: usize) {
    rt.update(move |s, _| {
        s.nav = Nav::Console;
        s.clear_logs();
        for i in 0..count {
            s.add_log(
                LogLevel::Info,
                format!("[Test] log line {i} with enough text to render on screen"),
            );
        }
    });
    rt.frame(0.0);
    settle(rt);
}

fn settle(rt: &mut Runtime<LessState>) {
    for _ in 0..30 {
        rt.frame(DT);
    }
}

fn rendered_message_keys(rt: &Runtime<LessState>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter_map(|e| e.key)
        .filter(|k| k.starts_with("log-message-"))
        .collect()
}

fn message_text(rt: &Runtime<LessState>, key: &str) -> String {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.text)
        .unwrap_or_default()
}

#[test]
fn large_log_history_is_virtualized() {
    let mut rt = runtime();
    fill_logs(&mut rt, 2000);
    let rendered = rendered_message_keys(&rt);
    assert!(!rendered.is_empty());
    assert!(
        rendered.len() < 120,
        "expected only a window of log rows, got {}",
        rendered.len()
    );
    assert!(
        rt.find("log-message-1999").is_some(),
        "latest log should be mounted at the bottom"
    );

    rt.update(|_, tx| tx.scroll_to_instant("console-output", 0.0, 0.0));
    settle(&mut rt);
    assert!(
        rt.find("log-message-0").is_some(),
        "oldest log should mount after scrolling to the top"
    );
    assert!(rendered_message_keys(&rt).len() < 120);
}

#[test]
fn scrolling_up_detaches_from_new_logs() {
    let mut rt = runtime();
    fill_logs(&mut rt, 300);
    let (_, bottom) = rt
        .scroll_offset_f64("console-output")
        .expect("console viewport offset");
    assert!(bottom > 1000.0, "log history should overflow: {bottom}");

    let viewport = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("console-output"))
        .expect("console viewport");
    let (x, y) = (
        viewport.rect[0] + viewport.rect[2] / 2.0,
        viewport.rect[1] + viewport.rect[3] / 2.0,
    );
    rt.wheel(x, y, 120.0);
    settle(&mut rt);
    let (_, scrolled) = rt
        .scroll_offset_f64("console-output")
        .expect("console viewport offset");
    assert!(
        scrolled < bottom - 50.0,
        "wheel up should move away from the bottom: bottom={bottom}, got={scrolled}"
    );

    rt.update(|s, _| {
        s.add_log(LogLevel::Info, "[Test] appended while reading older lines");
    });
    settle(&mut rt);
    let (_, detached) = rt
        .scroll_offset_f64("console-output")
        .expect("console viewport offset");
    assert!(
        detached < bottom,
        "detached scroll must not snap to the newest log: bottom={bottom}, got={detached}"
    );

    rt.update(|_, tx| tx.scroll_to_bottom("console-output"));
    settle(&mut rt);
    let (_, before_follow) = rt
        .scroll_offset_f64("console-output")
        .expect("console viewport offset");
    rt.update(|s, _| s.add_log(LogLevel::Info, "[Test] appended at the bottom"));
    settle(&mut rt);
    let (_, after_follow) = rt
        .scroll_offset_f64("console-output")
        .expect("console viewport offset");
    assert!(
        after_follow > before_follow,
        "at the bottom, new logs should stay in view: before={before_follow}, after={after_follow}"
    );
    assert!(rt.find("log-message-301").is_some());
}

#[test]
fn clear_and_refill_replaces_rendered_rows() {
    let mut rt = runtime();
    rt.update(|s, _| s.nav = Nav::Console);
    rt.frame(0.0);
    assert!(message_text(&rt, "log-message-0").contains("Initializing"));

    rt.update(|s, _| {
        s.clear_logs();
        for i in 0..3 {
            s.add_log(LogLevel::Info, format!("replacement line {i}"));
        }
    });
    settle(&mut rt);
    assert_eq!(message_text(&rt, "log-message-0"), "replacement line 0");
    assert_eq!(message_text(&rt, "log-message-2"), "replacement line 2");
}

#[test]
fn level_filter_remaps_virtual_rows() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Console;
        s.clear_logs();
        for i in 0..100 {
            let level = if i % 10 == 0 {
                LogLevel::Warn
            } else {
                LogLevel::Info
            };
            s.add_log(level, format!("[Test] line {i}"));
        }
    });
    rt.frame(0.0);
    settle(&mut rt);

    let (x, y) = rt.find("log-filter-WARN").expect("warn filter");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.visible_logs().count(), 10);
    assert_eq!(message_text(&rt, "log-message-0"), "[Test] line 0");
    assert_eq!(message_text(&rt, "log-message-9"), "[Test] line 90");
    assert!(rt.find("log-message-10").is_none());
}

#[test]
fn long_log_lines_wrap_within_card_width_without_changing_line_count() {
    for width in [1040.0, 1360.0, 1920.0] {
        let mut rt = runtime_at(width, 860.0);
        rt.update(|s, _| {
            s.nav = Nav::Console;
            s.clear_logs();
            s.add_log(
                LogLevel::Info,
                format!(
                    "<log4j:Event logger=\"net.minecraft.client.renderer.texture.TextureAtlas\" payload=\"{}\" />",
                    "x".repeat(240)
                ),
            );
            s.add_log(LogLevel::Info, "short line");
        });
        rt.frame(0.0);
        settle(&mut rt);

        let elements = rt.elements();
        let by_key = |key: &str| {
            elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key} at width {width}"))
        };
        let card = &by_key("console-card").rect;
        let message = by_key("log-message-0");
        let size = message.text_size.expect("wrapped message text size");
        assert!(
            card[0] + card[2] <= width + 0.5,
            "console card must fit the window at width {width}: {card:?}"
        );
        assert!(
            message.rect[0] + message.rect[2] <= card[0] + card[2] + 0.5,
            "message must stay inside the card at width {width}: msg={:?}, card={card:?}",
            message.rect
        );
        assert!(!message.text_cut, "wrapped log text must not be clipped");
        assert!(
            size[1] > 18.0,
            "long log line should wrap at width {width}: {size:?}"
        );
        assert_eq!(
            by_key("console-lines").text.as_deref(),
            Some("2 lines"),
            "wrapping must not change the logical line count at width {width}"
        );
    }
}

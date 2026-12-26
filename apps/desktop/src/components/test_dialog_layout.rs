use super::dialog_layout::DialogLayout;

#[test]
fn wide_window_uses_two_panes_with_max_modal_width() {
    let layout = DialogLayout::for_viewport(1360.0, 860.0);
    assert!(!layout.compact);
    assert_eq!(layout.width, 920.0);
    assert_eq!(layout.rail_width, 240.0);
    assert_eq!(layout.max_height, 812.0);
    assert!(layout.body_max_height > 600.0);
    assert_eq!(layout.main_inner_width, 920.0 - 240.0 - 40.0);
}

#[test]
fn minimum_window_keeps_two_panes_and_fits_inside_window() {
    let layout = DialogLayout::for_viewport(1040.0, 700.0);
    assert!(!layout.compact);
    assert_eq!(layout.width, 920.0);
    assert_eq!(layout.rail_width, 228.0);
    assert_eq!(layout.max_height, 652.0);
    assert!(layout.body_max_height < layout.max_height);
    assert!(layout.main_inner_width > 0.0);
    assert!(layout.width <= 1040.0 - 48.0);
}

#[test]
fn narrow_window_collapses_the_provider_rail() {
    let layout = DialogLayout::for_viewport(860.0, 700.0);
    assert!(layout.compact);
    assert_eq!(layout.rail_width, 0.0);
    assert_eq!(layout.width, 640.0);
    assert_eq!(layout.max_height, 668.0);
    assert_eq!(layout.main_inner_width, 640.0 - 32.0);
}

#[test]
fn narrow_modal_width_shrinks_below_cap() {
    let layout = DialogLayout::for_viewport(600.0, 480.0);
    assert!(layout.compact);
    assert_eq!(layout.width, 568.0);
    assert_eq!(layout.max_height, 448.0);
}

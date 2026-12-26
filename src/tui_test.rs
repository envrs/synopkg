use {super::*, std::collections::VecDeque};

fn fake_row(name: &str) -> UpdateRow {
  UpdateRow {
    group_idx: 0,
    group_label: "Default".to_string(),
    dependency_name: name.to_string(),
    dependency_outdated_count: 1,
    bucket_count: 1,
    current_raw: "^1.0.0".to_string(),
    current_time_label: None,
    target_raw: "^1.0.1".to_string(),
    target_time_label: None,
    instance_indices: vec![],
  }
}

fn rows(n: usize) -> Vec<UpdateRow> {
  (0..n).map(|i| fake_row(&format!("dep-{i}"))).collect()
}

fn strip_ansi(s: &str) -> String {
  let mut out = String::with_capacity(s.len());
  let mut chars = s.chars().peekable();
  while let Some(c) = chars.next() {
    if c == '\x1b' && chars.peek() == Some(&'[') {
      chars.next();
      for c2 in chars.by_ref() {
        if matches!(c2, '@'..='~') {
          break;
        }
      }
      continue;
    }
    out.push(c);
  }
  out
}

struct FailingWriter;

impl Write for FailingWriter {
  fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
    Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "broken pipe"))
  }

  fn flush(&mut self) -> std::io::Result<()> {
    Ok(())
  }
}

mod clamp_viewport {
  use super::*;

  #[test]
  fn cursor_inside_viewport_keeps_top_unchanged() {
    assert_eq!(clamp_viewport(5, 0, 10), 0);
    assert_eq!(clamp_viewport(0, 0, 10), 0);
    assert_eq!(clamp_viewport(9, 0, 10), 0);
  }

  #[test]
  fn cursor_above_viewport_pulls_top_to_cursor() {
    assert_eq!(clamp_viewport(2, 5, 10), 2);
    assert_eq!(clamp_viewport(0, 100, 10), 0);
  }

  #[test]
  fn cursor_below_viewport_pushes_top_to_cursor_minus_visible_plus_one() {
    // visible=10, cursor=10, top=0 → cursor at row 10 is just past last visible (rows 0..=9).
    assert_eq!(clamp_viewport(10, 0, 10), 1);
    // cursor=15, visible=10 → top must be 6 so rows 6..=15 are shown.
    assert_eq!(clamp_viewport(15, 0, 10), 6);
  }

  #[test]
  fn boundary_cursor_at_top_edge_is_visible() {
    // cursor exactly at viewport_top stays in view (no scroll).
    assert_eq!(clamp_viewport(5, 5, 10), 5);
  }

  #[test]
  fn boundary_cursor_at_bottom_edge_is_visible() {
    // cursor at viewport_top + visible - 1 is the last visible line.
    assert_eq!(clamp_viewport(14, 5, 10), 5);
  }

  #[test]
  fn zero_visible_returns_zero() {
    assert_eq!(clamp_viewport(5, 3, 0), 0);
  }
}

mod clamp_after_resize {
  use super::*;

  #[test]
  fn shrinks_top_when_viewport_overshoots_end() {
    // total=20 lines, visible=10 → max_top=10. top=15 must clamp to 10.
    assert_eq!(clamp_after_resize(15, 20, 10), 10);
  }

  #[test]
  fn keeps_top_when_inside_bounds() {
    assert_eq!(clamp_after_resize(3, 20, 10), 3);
  }

  #[test]
  fn small_list_clamps_top_to_zero() {
    // total=5, visible=10 → max_top = 0.
    assert_eq!(clamp_after_resize(7, 5, 10), 0);
  }
}

mod picker_state {
  use super::*;

  #[test]
  fn visible_content_rows_subtracts_three() {
    let rows: Vec<UpdateRow> = vec![];
    let s = PickerState::new(&rows, 80, 24);
    assert_eq!(s.visible_content_rows(), 21);
  }

  #[test]
  fn visible_content_rows_saturates_at_zero() {
    let rows: Vec<UpdateRow> = vec![];
    let s = PickerState::new(&rows, 80, 2);
    assert_eq!(s.visible_content_rows(), 0);
  }
}

mod handle_key {
  use super::*;

  fn press<'a>(state: &mut PickerState<'a>, code: KeyCode) -> KeyOutcome {
    handle_key(state, code, KeyModifiers::NONE)
  }

  #[test]
  fn down_advances_cursor() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    assert_eq!(press(&mut s, KeyCode::Down), KeyOutcome::Continue);
    assert_eq!(s.cursor_idx, 1);
  }

  #[test]
  fn j_advances_like_down() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    press(&mut s, KeyCode::Char('j'));
    assert_eq!(s.cursor_idx, 1);
  }

  #[test]
  fn down_at_last_wraps_to_zero() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 2;
    press(&mut s, KeyCode::Down);
    assert_eq!(s.cursor_idx, 0);
  }

  #[test]
  fn up_at_zero_wraps_to_last() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    press(&mut s, KeyCode::Up);
    assert_eq!(s.cursor_idx, 2);
  }

  #[test]
  fn k_retreats_like_up() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 2;
    press(&mut s, KeyCode::Char('k'));
    assert_eq!(s.cursor_idx, 1);
  }

  #[test]
  fn pgdn_jumps_a_full_page() {
    let rows = rows(50);
    let mut s = PickerState::new(&rows, 80, 24); // visible = 21
    press(&mut s, KeyCode::PageDown);
    assert_eq!(s.cursor_idx, 21);
  }

  #[test]
  fn pgdn_clamps_to_last_row() {
    let rows = rows(10);
    let mut s = PickerState::new(&rows, 80, 24);
    press(&mut s, KeyCode::PageDown);
    assert_eq!(s.cursor_idx, 9);
  }

  #[test]
  fn pgup_jumps_a_full_page_back() {
    let rows = rows(50);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 30;
    press(&mut s, KeyCode::PageUp);
    assert_eq!(s.cursor_idx, 9);
  }

  #[test]
  fn pgup_saturates_at_zero() {
    let rows = rows(50);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 5;
    press(&mut s, KeyCode::PageUp);
    assert_eq!(s.cursor_idx, 0);
  }

  #[test]
  fn home_jumps_to_first() {
    let rows = rows(10);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 7;
    press(&mut s, KeyCode::Home);
    assert_eq!(s.cursor_idx, 0);
  }

  #[test]
  fn end_jumps_to_last() {
    let rows = rows(10);
    let mut s = PickerState::new(&rows, 80, 24);
    press(&mut s, KeyCode::End);
    assert_eq!(s.cursor_idx, 9);
  }

  #[test]
  fn space_toggles_only_focused_row() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    s.cursor_idx = 1;
    press(&mut s, KeyCode::Char(' '));
    assert_eq!(s.selection, vec![true, false, true]);
    press(&mut s, KeyCode::Char(' '));
    assert_eq!(s.selection, vec![true, true, true]);
  }

  #[test]
  fn a_unselects_all_when_some_selected() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    s.selection = vec![true, false, true];
    press(&mut s, KeyCode::Char('a'));
    assert_eq!(s.selection, vec![true, true, true]);
  }

  #[test]
  fn a_unselects_all_when_all_selected() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    press(&mut s, KeyCode::Char('a'));
    assert_eq!(s.selection, vec![false, false, false]);
  }

  #[test]
  fn ctrl_c_cancels() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    let outcome = handle_key(&mut s, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(outcome, KeyOutcome::Cancel);
  }

  #[test]
  fn ctrl_a_and_a_plain_c_do_nothing() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    assert_eq!(handle_key(&mut s, KeyCode::Char('a'), KeyModifiers::CONTROL), KeyOutcome::Continue);
    assert_eq!(press(&mut s, KeyCode::Char('c')), KeyOutcome::Continue);
    assert_eq!(s.selection, vec![true, true, true]);
  }

  #[test]
  fn esc_cancels() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    assert_eq!(press(&mut s, KeyCode::Esc), KeyOutcome::Cancel);
  }

  #[test]
  fn q_cancels() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    assert_eq!(press(&mut s, KeyCode::Char('q')), KeyOutcome::Cancel);
  }

  #[test]
  fn enter_confirms() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    assert_eq!(press(&mut s, KeyCode::Enter), KeyOutcome::Confirm);
  }

  #[test]
  fn unknown_key_is_continue_and_no_state_change() {
    let rows = rows(3);
    let mut s = PickerState::new(&rows, 80, 24);
    let outcome = press(&mut s, KeyCode::F(1));
    assert_eq!(outcome, KeyOutcome::Continue);
    assert_eq!(s.cursor_idx, 0);
    assert_eq!(s.selection, vec![true, true, true]);
  }
}

mod live_tui {
  use super::*;

  #[test]
  #[allow(clippy::default_constructed_unit_structs)]
  fn new_and_default_return_empty_for_zero_rows() {
    assert_eq!(LiveTui::new().readiness(0), TuiReadiness::Empty);
    assert_eq!(LiveTui::default().readiness(0), TuiReadiness::Empty);
  }

  #[test]
  fn pick_returns_none_when_no_terminal_can_be_put_in_raw_mode() {
    // With a controlling terminal, enabling raw mode would succeed and the
    // picker would block waiting for keystrokes, so this path is headless-only.
    #[cfg(unix)]
    if std::fs::File::open("/dev/tty").is_ok() {
      return;
    }
    let rows = rows(1);
    assert_eq!(LiveTui::new().pick(&rows, 80, 24), None);
  }
}

mod check_readiness {
  use super::*;

  #[test]
  fn zero_rows_returns_empty_without_measuring() {
    let result = check_readiness(0, false, || panic!("should not measure when row_count is 0"));
    assert_eq!(result, TuiReadiness::Empty);
  }

  #[test]
  fn non_tty_returns_not_tty_without_measuring() {
    let result = check_readiness(3, false, || panic!("should not measure when stdout is not a tty"));
    assert_eq!(result, TuiReadiness::NotTty);
  }

  #[test]
  fn unmeasurable_terminal_returns_cannot_measure() {
    let result = check_readiness(3, true, || None);
    assert_eq!(result, TuiReadiness::CannotMeasure);
  }

  #[test]
  fn width_below_minimum_returns_too_small() {
    let result = check_readiness(3, true, || Some((MIN_TERMINAL_WIDTH - 1, 24)));
    assert_eq!(
      result,
      TuiReadiness::TooSmall {
        cols: MIN_TERMINAL_WIDTH - 1,
        rows: 24,
        min_cols: MIN_TERMINAL_WIDTH,
        min_rows: MIN_TERMINAL_HEIGHT,
      }
    );
  }

  #[test]
  fn height_below_minimum_returns_too_small() {
    let result = check_readiness(3, true, || Some((80, MIN_TERMINAL_HEIGHT - 1)));
    assert_eq!(
      result,
      TuiReadiness::TooSmall {
        cols: 80,
        rows: MIN_TERMINAL_HEIGHT - 1,
        min_cols: MIN_TERMINAL_WIDTH,
        min_rows: MIN_TERMINAL_HEIGHT,
      }
    );
  }

  #[test]
  fn exact_minimum_dimensions_returns_ready() {
    let result = check_readiness(3, true, || Some((MIN_TERMINAL_WIDTH, MIN_TERMINAL_HEIGHT)));
    assert_eq!(
      result,
      TuiReadiness::Ready {
        cols: MIN_TERMINAL_WIDTH,
        rows: MIN_TERMINAL_HEIGHT,
      }
    );
  }

  #[test]
  fn larger_terminal_returns_ready() {
    let result = check_readiness(3, true, || Some((120, 40)));
    assert_eq!(result, TuiReadiness::Ready { cols: 120, rows: 40 });
  }
}

mod redraw {
  use super::*;

  #[test]
  fn writes_clear_hints_rows_padding_and_status() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut buf = Vec::new();

    redraw(&mut state, &mut buf).unwrap();

    let raw = String::from_utf8(buf).unwrap();
    assert!(raw.starts_with("\x1b[1;1H\x1b[2J"));

    let plain = strip_ansi(&raw);
    let rendered_lines: Vec<&str> = plain.split("\r\n").collect();
    // 2 hint rows + 7 visible content rows (3 content + 4 blank padding) + 1 status row.
    assert_eq!(rendered_lines.len(), 10);
    assert!(rendered_lines[0].contains("select,") && rendered_lines[0].contains("toggle,"));
    assert!(rendered_lines[1].contains("all,") && rendered_lines[1].contains("confirm,") && rendered_lines[1].contains("cancel"));
    assert!(rendered_lines[2].contains("Default"));
    assert!(rendered_lines[3].contains("dep-0"));
    assert!(rendered_lines[4].contains("dep-1"));
    assert_eq!(&rendered_lines[5..9], &["", "", "", ""]);
    assert_eq!(rendered_lines[9], "[1/2] • 2 selected\r");
  }

  #[test]
  fn clamps_viewport_to_keep_focused_row_visible_and_updates_status() {
    let rows = rows(10);
    let mut state = PickerState::new(&rows, 80, 6); // visible = 3
    state.cursor_idx = 8; // line index 9 (after group header at line 0)
    state.selection[0] = false;
    state.selection[8] = false;
    let mut buf = Vec::new();

    redraw(&mut state, &mut buf).unwrap();

    assert_eq!(state.viewport_top, 7);
    let plain = strip_ansi(&String::from_utf8(buf).unwrap());
    assert!(!plain.contains("dep-0"));
    assert!(plain.contains("dep-6"));
    assert!(plain.contains("dep-7"));
    assert!(plain.contains("dep-8"));
    assert!(plain.ends_with("[9/10] • 8 selected\r"));
  }

  #[test]
  fn clamps_overshot_viewport_after_resize() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10); // visible = 7, total lines = 4
    state.viewport_top = 5;
    let mut buf = Vec::new();

    redraw(&mut state, &mut buf).unwrap();

    assert_eq!(state.viewport_top, 0);
  }

  #[test]
  fn zero_visible_rows_still_renders_hints_and_status() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 3);
    let mut buf = Vec::new();

    redraw(&mut state, &mut buf).unwrap();

    let plain = strip_ansi(&String::from_utf8(buf).unwrap());
    let rendered_lines: Vec<&str> = plain.split("\r\n").collect();
    assert_eq!(rendered_lines.len(), 3);
    assert!(rendered_lines[2].ends_with("[1/2] • 2 selected\r"));
    assert_eq!(state.viewport_top, 0);
  }

  #[test]
  fn propagates_writer_error() {
    let rows = rows(1);
    let mut state = PickerState::new(&rows, 80, 10);

    let err = redraw(&mut state, &mut FailingWriter).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe);
  }
}

mod run_picker_loop {
  use super::*;

  fn key_event(code: KeyCode, kind: KeyEventKind) -> Event {
    Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
  }

  fn press_event(code: KeyCode) -> Event {
    key_event(code, KeyEventKind::Press)
  }

  fn feed(events: impl IntoIterator<Item = Event>) -> impl FnMut() -> std::io::Result<Event> {
    let mut queue: VecDeque<Event> = events.into_iter().collect();
    move || queue.pop_front().ok_or_else(|| std::io::Error::other("unexpected end of events"))
  }

  #[test]
  fn confirm_returns_all_selected_indices_by_default() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(&mut state, &mut out, feed([press_event(KeyCode::Enter)])).unwrap();
    assert_eq!(picks, Some(vec![0, 1, 2]));
  }

  #[test]
  fn toggle_and_navigate_then_confirm_returns_filtered_indices() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(
      &mut state,
      &mut out,
      feed([
        press_event(KeyCode::Down),
        press_event(KeyCode::Char(' ')),
        press_event(KeyCode::Down),
        press_event(KeyCode::Char(' ')),
        press_event(KeyCode::Enter),
      ]),
    )
    .unwrap();
    assert_eq!(picks, Some(vec![0]));
  }

  #[test]
  fn confirm_with_none_selected_returns_empty_vec() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(
      &mut state,
      &mut out,
      feed([press_event(KeyCode::Char('a')), press_event(KeyCode::Enter)]),
    )
    .unwrap();
    assert_eq!(picks, Some(vec![]));
  }

  #[test]
  fn cancel_with_esc_returns_none() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(&mut state, &mut out, feed([press_event(KeyCode::Esc)])).unwrap();
    assert_eq!(picks, None);
  }

  #[test]
  fn ignores_non_press_key_events() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(
      &mut state,
      &mut out,
      feed([
        key_event(KeyCode::Esc, KeyEventKind::Release),
        key_event(KeyCode::Down, KeyEventKind::Repeat),
        press_event(KeyCode::Enter),
      ]),
    )
    .unwrap();
    assert_eq!(picks, Some(vec![0, 1, 2]));
    assert_eq!(state.cursor_idx, 0);
  }

  #[test]
  fn handles_resize_event_and_updates_dimensions() {
    let rows = rows(3);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(&mut state, &mut out, feed([Event::Resize(60, 12), press_event(KeyCode::Enter)])).unwrap();
    assert_eq!(picks, Some(vec![0, 1, 2]));
    assert_eq!(state.terminal_width, 60);
    assert_eq!(state.terminal_height, 12);
  }

  #[test]
  fn ignores_unrelated_events() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let picks = run_picker_loop(&mut state, &mut out, feed([Event::FocusGained, press_event(KeyCode::Enter)])).unwrap();
    assert_eq!(picks, Some(vec![0, 1]));
  }

  #[test]
  fn propagates_read_event_error() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 10);
    let mut out = Vec::new();

    let err = run_picker_loop(&mut state, &mut out, || Err(std::io::Error::other("read failed"))).unwrap_err();
    assert_eq!(err.to_string(), "read failed");
  }

  #[test]
  fn propagates_redraw_write_error() {
    let rows = rows(2);
    let mut state = PickerState::new(&rows, 80, 10);

    let err = run_picker_loop(&mut state, FailingWriter, || panic!("should fail during redraw")).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe);
  }
}

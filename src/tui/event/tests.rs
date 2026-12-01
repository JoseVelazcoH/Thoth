use super::*;
use crate::tui::app::{DeleteOrigin, Mode, WsPane};
use crate::workspaces::WorkspaceRow;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

const NOW: i64 = 1_700_000_000;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    }
}

fn ctrl(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::CONTROL,
        kind: KeyEventKind::Press,
        state: KeyEventState::NONE,
    }
}

fn app_with_rows() -> App {
    let mut app = App::new();
    app.all_rows = vec![
        crate::search::CommandRow {
            id: 1,
            timestamp: 2000,
            project: String::from("p"),
            tags: String::from("[]"),
            exit_code: 0,
            duration_ms: 100,
            directory: String::from("/tmp"),
            command: String::from("git status"),
            session_id: String::from("s1"),
            workspace: None,
        },
        crate::search::CommandRow {
            id: 2,
            timestamp: 1000,
            project: String::from("p"),
            tags: String::from("[]"),
            exit_code: 0,
            duration_ms: 100,
            directory: String::from("/tmp"),
            command: String::from("ls -la"),
            session_id: String::from("s1"),
            workspace: None,
        },
    ];
    app.recompute();
    app
}

fn app_with_workspaces() -> App {
    let mut app = App::new();
    app.tab = Tab::Workspaces;
    app.workspaces = vec![
        WorkspaceRow {
            name: "ws-new".into(),
            command_count: 3,
            first_ts: 1000,
            last_ts: 3000,
        },
        WorkspaceRow {
            name: "ws-old".into(),
            command_count: 1,
            first_ts: 500,
            last_ts: 1000,
        },
    ];
    app.ws_selected = 0;
    app
}

fn app_with_workspaces_and_commands() -> App {
    let mut app = app_with_workspaces();
    app.ws_commands = vec![crate::search::CommandRow {
        id: 10,
        command: "git status".into(),
        directory: "/tmp".into(),
        project: "p".into(),
        session_id: "s1".into(),
        timestamp: 1000,
        exit_code: 0,
        duration_ms: 100,
        tags: "[]".into(),
        workspace: Some("ws-new".into()),
    }];
    app
}

#[test]
fn ctrl_c_sets_no_action_and_exits() {
    let mut app = app_with_rows();
    let outcome = handle_key(ctrl(KeyCode::Char('c')), &mut app, NOW);
    assert!(app.action.is_none());
    assert!(matches!(outcome, Outcome::Exit));
}

#[test]
fn history_insert_enter_sets_run_action_and_exits() {
    let mut app = app_with_rows();
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(matches!(&app.action, Some(Action::Run(cmd)) if cmd == "git status"));
}

#[test]
fn history_insert_tab_sets_edit_action_and_exits() {
    let mut app = app_with_rows();
    let outcome = handle_key(key(KeyCode::Tab), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(matches!(&app.action, Some(Action::Edit(cmd)) if cmd == "git status"));
}

#[test]
fn history_insert_esc_enters_normal_mode_no_exit() {
    let mut app = app_with_rows();
    assert_eq!(app.mode, Mode::Insert);
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn history_normal_i_enters_insert_mode() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('i')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert_eq!(app.mode, Mode::Insert);
}

#[test]
fn history_normal_slash_enters_insert_mode() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('/')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert_eq!(app.mode, Mode::Insert);
}

#[test]
fn history_normal_j_moves_down() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    app.selected = 1;
    handle_key(key(KeyCode::Char('j')), &mut app, NOW);
    assert_eq!(app.selected, 0);
}

#[test]
fn history_normal_k_moves_up() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    app.selected = 0;
    handle_key(key(KeyCode::Char('k')), &mut app, NOW);
    assert_eq!(app.selected, 1);
}

#[test]
fn history_normal_d_opens_delete_confirm() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('d')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.confirm.is_some());
    assert!(matches!(
        app.confirm.as_ref().unwrap(),
        Confirm::Delete(d) if matches!(d.origin, DeleteOrigin::History)
    ));
}

#[test]
fn history_normal_enter_runs_and_exits() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(matches!(&app.action, Some(Action::Run(_))));
}

#[test]
fn history_normal_q_exits() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('q')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
}

#[test]
fn history_normal_esc_exits() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
}

#[test]
fn typing_and_backspace_flag_search_refresh() {
    let mut app = app_with_rows();
    assert!(!app.needs_search_refresh);
    handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    assert!(app.needs_search_refresh);
    app.needs_search_refresh = false;
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert!(app.needs_search_refresh);
}

#[test]
fn history_insert_typing_still_filters_regression() {
    let mut app = app_with_rows();
    assert_eq!(app.mode, Mode::Insert);
    handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    assert_eq!(app.query, "g");
}

#[test]
fn history_insert_up_arrow_moves_to_older_command() {
    let mut app = app_with_rows();
    app.selected = 0;
    handle_key(key(KeyCode::Up), &mut app, NOW);
    assert_eq!(app.selected, 1);
}

#[test]
fn history_insert_down_arrow_moves_to_newer_command() {
    let mut app = app_with_rows();
    app.selected = 1;
    handle_key(key(KeyCode::Down), &mut app, NOW);
    assert_eq!(app.selected, 0);
}

#[test]
fn history_ctrl_p_moves_up() {
    let mut app = app_with_rows();
    app.selected = 0;
    handle_key(ctrl(KeyCode::Char('p')), &mut app, NOW);
    assert_eq!(app.selected, 1);
}

#[test]
fn history_ctrl_n_moves_down() {
    let mut app = app_with_rows();
    app.selected = 1;
    handle_key(ctrl(KeyCode::Char('n')), &mut app, NOW);
    assert_eq!(app.selected, 0);
}

#[test]
fn backspace_removes_last_char() {
    let mut app = app_with_rows();
    app.query = String::from("git");
    app.recompute();
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert_eq!(app.query, "gi");
}

#[test]
fn backspace_on_empty_query_is_noop() {
    let mut app = app_with_rows();
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert_eq!(app.query, "");
}

#[test]
fn typing_filters_results() {
    let mut app = app_with_rows();
    handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    handle_key(key(KeyCode::Char('i')), &mut app, NOW);
    handle_key(key(KeyCode::Char('t')), &mut app, NOW);
    assert!(!app.filtered.is_empty());
    assert_eq!(app.all_rows[app.filtered[0]].command, "git status");
}

#[test]
fn enter_on_empty_list_exits_without_action() {
    let mut app = App::new();
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(app.action.is_none());
}

#[test]
fn up_at_oldest_is_noop() {
    let mut app = app_with_rows();
    app.selected = 1;
    handle_key(key(KeyCode::Up), &mut app, NOW);
    assert_eq!(app.selected, 1, "Up at oldest row must not go further");
}

#[test]
fn down_at_newest_is_noop() {
    let mut app = app_with_rows();
    app.selected = 0;
    handle_key(key(KeyCode::Down), &mut app, NOW);
    assert_eq!(app.selected, 0, "Down at newest row must not go further");
}

#[test]
fn left_switches_to_history_tab() {
    let mut app = App::new();
    app.tab = Tab::Workspaces;
    handle_key(key(KeyCode::Left), &mut app, NOW);
    assert_eq!(app.tab, Tab::History);
}

#[test]
fn right_switches_to_workspaces_tab() {
    let mut app = App::new();
    app.workspaces = vec![WorkspaceRow {
        name: "ws1".into(),
        command_count: 1,
        first_ts: 1000,
        last_ts: 2000,
    }];
    handle_key(key(KeyCode::Right), &mut app, NOW);
    assert_eq!(app.tab, Tab::Workspaces);
}

#[test]
fn right_on_workspaces_stays_workspaces() {
    let mut app = App::new();
    app.tab = Tab::Workspaces;
    app.workspaces = vec![WorkspaceRow {
        name: "ws1".into(),
        command_count: 1,
        first_ts: 1000,
        last_ts: 2000,
    }];
    handle_key(key(KeyCode::Right), &mut app, NOW);
    assert_eq!(app.tab, Tab::Workspaces);
}

#[test]
fn left_on_history_stays_history() {
    let mut app = App::new();
    assert_eq!(app.tab, Tab::History);
    handle_key(key(KeyCode::Left), &mut app, NOW);
    assert_eq!(app.tab, Tab::History);
}

#[test]
fn ws_up_changes_ws_selected_not_history_selected() {
    let mut app = app_with_workspaces();
    app.ws_selected = 1;
    let history_selected_before = app.selected;
    handle_key(key(KeyCode::Up), &mut app, NOW);
    assert_eq!(
        app.selected, history_selected_before,
        "history selected must not change"
    );
    assert_eq!(app.ws_selected, 0);
}

#[test]
fn ws_down_increases_ws_selected() {
    let mut app = app_with_workspaces();
    app.ws_selected = 0;
    handle_key(key(KeyCode::Down), &mut app, NOW);
    assert_eq!(app.ws_selected, 1);
}

#[test]
fn ws_enter_opens_confirm_modal() {
    let mut app = app_with_workspaces_and_commands();
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.confirm.is_some(), "Enter must open confirm modal");
}

#[test]
fn ws_char_does_not_modify_query() {
    let mut app = app_with_workspaces();
    handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    assert_eq!(app.query, "", "typing in Workspaces must not modify query");
}

#[test]
fn ws_backspace_does_not_modify_query() {
    let mut app = app_with_workspaces();
    app.query = "existing".into();
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert_eq!(
        app.query, "existing",
        "backspace in Workspaces must not modify query"
    );
}

#[test]
fn history_enter_still_exits_with_run() {
    let mut app = app_with_rows();
    assert_eq!(app.tab, Tab::History);
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(matches!(&app.action, Some(Action::Run(_))));
}

#[test]
fn history_char_still_filters() {
    let mut app = app_with_rows();
    assert_eq!(app.tab, Tab::History);
    handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    assert_eq!(app.query, "g");
}

#[test]
fn confirm_replay_y_sets_replay_workspace_clears_confirm_and_exits() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(app.confirm.is_some());
    let outcome = handle_key(key(KeyCode::Char('y')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(app.confirm.is_none(), "confirm must be cleared after y");
    assert_eq!(app.replay_workspace, Some("ws-new".into()));
}

#[test]
fn confirm_replay_n_cancels_and_continues() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    let outcome = handle_key(key(KeyCode::Char('n')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.confirm.is_none());
    assert!(app.replay_workspace.is_none());
}

#[test]
fn confirm_replay_esc_cancels_and_continues() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.confirm.is_none());
}

#[test]
fn ctrl_c_exits_even_with_confirm_open() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(app.confirm.is_some());
    let outcome = handle_key(ctrl(KeyCode::Char('c')), &mut app, NOW);
    assert!(
        matches!(outcome, Outcome::Exit),
        "Ctrl-C must exit from any state"
    );
    assert!(app.action.is_none());
}

#[test]
fn delete_confirm_y_sets_pending_delete_continue_not_exit() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('d')), &mut app, NOW);
    assert!(app.confirm.is_some());
    let expected_id = if let Some(Confirm::Delete(d)) = app.confirm.as_ref() {
        d.id
    } else {
        panic!("expected Delete confirm");
    };
    let outcome = handle_key(key(KeyCode::Char('y')), &mut app, NOW);
    assert!(
        matches!(outcome, Outcome::Continue),
        "delete y must Continue, not Exit"
    );
    assert!(app.confirm.is_none());
    assert!(matches!(app.pending_delete, Some((id, DeleteOrigin::History)) if id == expected_id));
}

#[test]
fn delete_confirm_n_cancels_and_continues() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('d')), &mut app, NOW);
    let outcome = handle_key(key(KeyCode::Char('n')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.confirm.is_none());
    assert!(app.pending_delete.is_none());
}

#[test]
fn ws_tab_toggles_pane() {
    let mut app = app_with_workspaces();
    assert_eq!(app.ws_pane, WsPane::List);
    handle_key(key(KeyCode::Tab), &mut app, NOW);
    assert_eq!(app.ws_pane, WsPane::Commands);
    handle_key(key(KeyCode::Tab), &mut app, NOW);
    assert_eq!(app.ws_pane, WsPane::List);
}

#[test]
fn ws_commands_pane_d_opens_delete_confirm_with_ws_command_id() {
    let mut app = app_with_workspaces_and_commands();
    app.ws_pane = WsPane::Commands;
    app.ws_cmd_selected = 0;
    let expected_id = app.ws_commands[0].id;
    let outcome = handle_key(key(KeyCode::Char('d')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(
        matches!(app.confirm.as_ref(), Some(Confirm::Delete(d)) if d.id == expected_id && matches!(d.origin, DeleteOrigin::Workspace))
    );
}

#[test]
fn ws_esc_exits() {
    let mut app = app_with_workspaces();
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
}

#[test]
fn confirm_other_key_does_not_leak_through() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    let query_before = app.query.clone();
    let outcome = handle_key(key(KeyCode::Char('g')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert_eq!(
        app.query, query_before,
        "typing must not leak to query while confirm is open"
    );
    assert!(
        app.confirm.is_some(),
        "confirm must stay open on unknown key"
    );
}

#[test]
fn confirm_left_does_not_change_tab() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    let tab_before = app.tab;
    handle_key(key(KeyCode::Left), &mut app, NOW);
    assert_eq!(
        app.tab, tab_before,
        "Left must not change tab while confirm is open"
    );
}

#[test]
fn history_enter_still_exits_with_run_regression() {
    let mut app = app_with_rows();
    assert_eq!(app.tab, Tab::History);
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Exit));
    assert!(matches!(&app.action, Some(Action::Run(_))));
}

#[test]
fn ws_enter_is_continue_not_exit() {
    let mut app = app_with_workspaces();
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(
        matches!(outcome, Outcome::Continue),
        "Workspaces Enter must be Continue"
    );
}

#[test]
fn ws_enter_does_not_change_tab_or_filters() {
    let mut app = app_with_workspaces();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert_eq!(app.tab, Tab::Workspaces, "Enter must not change tab");
    assert!(
        app.filters.session.is_none(),
        "Enter must not set session filter"
    );
}

#[test]
fn replay_confirm_is_still_replay_type() {
    let mut app = app_with_workspaces_and_commands();
    handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(
        matches!(app.confirm.as_ref(), Some(Confirm::Replay(_))),
        "Enter in Workspaces List must open Replay confirm, not Delete"
    );
}

#[test]
fn history_normal_e_opens_edit() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(
        app.edit.is_some(),
        "e must open edit modal in History Normal"
    );
}

#[test]
fn ws_commands_e_opens_edit() {
    let mut app = app_with_workspaces_and_commands();
    app.ws_pane = WsPane::Commands;
    let outcome = handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.edit.is_some(), "e must open edit modal in Ws Commands");
}

#[test]
fn edit_char_appends_to_buffer_not_query() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(app.edit.is_some());
    let query_before = app.query.clone();
    handle_key(key(KeyCode::Char('x')), &mut app, NOW);
    assert_eq!(
        app.query, query_before,
        "typing while editing must not change query"
    );
    assert!(
        app.edit.as_ref().unwrap().buffer.ends_with('x'),
        "x must append to edit buffer"
    );
}

#[test]
fn edit_backspace_removes_from_buffer() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    let original_len = app.edit.as_ref().unwrap().buffer.len();
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert_eq!(
        app.edit.as_ref().unwrap().buffer.len(),
        original_len.saturating_sub(1)
    );
}

#[test]
fn edit_enter_commits_and_sets_pending_edit() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(app.edit.is_some());
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.edit.is_none(), "edit must be cleared after Enter");
    assert!(
        app.pending_edit.is_some(),
        "pending_edit must be set after Enter"
    );
}

#[test]
fn edit_esc_cancels() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(app.edit.is_some());
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.edit.is_none(), "Esc must cancel edit");
    assert!(app.pending_edit.is_none());
}

#[test]
fn ctrl_c_exits_even_while_editing() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(app.edit.is_some());
    let outcome = handle_key(ctrl(KeyCode::Char('c')), &mut app, NOW);
    assert!(
        matches!(outcome, Outcome::Exit),
        "Ctrl-C must exit from edit mode"
    );
}

#[test]
fn left_right_do_not_switch_tabs_while_editing() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char('e')), &mut app, NOW);
    assert!(app.edit.is_some());
    let tab_before = app.tab;
    handle_key(key(KeyCode::Left), &mut app, NOW);
    handle_key(key(KeyCode::Right), &mut app, NOW);
    assert_eq!(
        app.tab, tab_before,
        "Left/Right must not switch tab while editing"
    );
}

#[test]
fn typing_in_insert_does_not_parse_dsl_filters() {
    let mut app = app_with_rows();
    for c in "project:thoth ".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    for c in "cargo".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    assert!(
        app.filters.project.is_none(),
        "typing in Insert must NOT parse DSL; filters.project must remain None"
    );
    assert_eq!(app.query, "project:thoth cargo");
}

#[test]
fn backspace_removes_last_char_raw() {
    let mut app = app_with_rows();
    for c in "project:x".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    handle_key(key(KeyCode::Backspace), &mut app, NOW);
    assert_eq!(app.query, "project:");
}

#[test]
fn normal_question_mark_sets_show_help() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char('?')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.show_help);
}

#[test]
fn any_key_clears_show_help() {
    let mut app = app_with_rows();
    app.show_help = true;
    let outcome = handle_key(key(KeyCode::Char('j')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(!app.show_help);
}

#[test]
fn plain_text_search_still_works() {
    let mut app = app_with_rows();
    for c in "git".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    assert_eq!(app.query, "git");
    assert!(!app.filtered.is_empty());
}

#[test]
fn normal_colon_opens_cmdline() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    let outcome = handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert_eq!(app.cmdline, Some(String::new()));
}

#[test]
fn cmdline_open_typing_appends_to_buffer_not_query() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    assert!(app.cmdline.is_some());
    let query_before = app.query.clone();
    handle_key(key(KeyCode::Char('p')), &mut app, NOW);
    assert_eq!(
        app.query, query_before,
        "typing while cmdline is open must not change query"
    );
    assert_eq!(app.cmdline, Some("p".to_string()));
}

#[test]
fn cmdline_enter_applies_and_closes() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    for c in "project:thoth".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    let outcome = handle_key(key(KeyCode::Enter), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.cmdline.is_none(), "Enter must close cmdline");
    assert_eq!(app.filters.project, Some("thoth".into()));
}

#[test]
fn cmdline_esc_cancels_without_applying() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    for c in "project:thoth".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    let outcome = handle_key(key(KeyCode::Esc), &mut app, NOW);
    assert!(matches!(outcome, Outcome::Continue));
    assert!(app.cmdline.is_none(), "Esc must close cmdline");
    assert!(app.filters.project.is_none(), "Esc must not apply filters");
}

#[test]
fn cmdline_ctrl_c_exits() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    let outcome = handle_key(ctrl(KeyCode::Char('c')), &mut app, NOW);
    assert!(
        matches!(outcome, Outcome::Exit),
        "Ctrl-C must exit from cmdline"
    );
}

#[test]
fn cmdline_left_right_tab_do_not_leak() {
    let mut app = app_with_rows();
    app.enter_normal_mode();
    handle_key(key(KeyCode::Char(':')), &mut app, NOW);
    let tab_before = app.tab;
    handle_key(key(KeyCode::Left), &mut app, NOW);
    handle_key(key(KeyCode::Right), &mut app, NOW);
    handle_key(key(KeyCode::Tab), &mut app, NOW);
    assert_eq!(
        app.tab, tab_before,
        "Left/Right/Tab must not leak while cmdline is open"
    );
    assert!(app.cmdline.is_some(), "cmdline must still be open");
}

#[test]
fn insert_typing_project_word_does_not_set_filter_regression() {
    let mut app = app_with_rows();
    assert_eq!(app.mode, Mode::Insert);
    for c in "project".chars() {
        handle_key(key(KeyCode::Char(c)), &mut app, NOW);
    }
    assert!(
        app.filters.project.is_none(),
        "typing 'project' in Insert mode must NOT set a project filter"
    );
}

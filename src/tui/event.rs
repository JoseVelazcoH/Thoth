use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::app::{Action, App, Confirm, Mode, Tab, WsPane};

fn handle_edit_key(key: KeyEvent, app: &mut App) -> Outcome {
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.action = None;
        return Outcome::Exit;
    }
    match key.code {
        KeyCode::Esc => {
            app.edit_cancel();
            Outcome::Continue
        }
        KeyCode::Enter => {
            app.edit_commit();
            Outcome::Continue
        }
        KeyCode::Backspace => {
            app.edit_backspace();
            Outcome::Continue
        }
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.edit_push(c);
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

fn handle_confirm_key(key: crossterm::event::KeyEvent, app: &mut App) -> Outcome {
    use crossterm::event::KeyCode;
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.action = None;
        return Outcome::Exit;
    }
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => match app.confirm.take() {
            Some(Confirm::Replay(r)) => {
                app.replay_workspace = Some(r.workspace);
                Outcome::Exit
            }
            Some(Confirm::Delete(d)) => {
                app.pending_delete = Some((d.id, d.origin));
                Outcome::Continue
            }
            None => Outcome::Continue,
        },
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            app.cancel_confirm();
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

pub enum Outcome {
    Continue,
    Exit,
}

fn handle_cmdline_key(key: KeyEvent, app: &mut App, now: i64) -> Outcome {
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.action = None;
        return Outcome::Exit;
    }
    match key.code {
        KeyCode::Enter => {
            app.cmdline_submit(now);
            Outcome::Continue
        }
        KeyCode::Esc => {
            app.cmdline_cancel();
            Outcome::Continue
        }
        KeyCode::Backspace => {
            app.cmdline_backspace();
            Outcome::Continue
        }
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.cmdline_push(c);
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

pub fn handle_key(key: KeyEvent, app: &mut App, now: i64) -> Outcome {
    if app.confirm.is_some() {
        return handle_confirm_key(key, app);
    }
    if app.edit.is_some() {
        return handle_edit_key(key, app);
    }
    if app.cmdline.is_some() {
        return handle_cmdline_key(key, app, now);
    }
    if app.show_help {
        app.show_help = false;
        return Outcome::Continue;
    }

    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.action = None;
            return Outcome::Exit;
        }
        KeyCode::Left => {
            app.prev_tab();
            return Outcome::Continue;
        }
        KeyCode::Right => {
            app.next_tab();
            return Outcome::Continue;
        }
        _ => {}
    }

    match app.tab {
        Tab::History => handle_history_key(key, app, now),
        Tab::Workspaces => handle_ws_key(key, app),
    }
}

fn handle_history_key(key: KeyEvent, app: &mut App, now: i64) -> Outcome {
    match app.mode {
        Mode::Insert => handle_history_insert_key(key, app, now),
        Mode::Normal => handle_history_normal_key(key, app),
    }
}

fn handle_history_insert_key(key: KeyEvent, app: &mut App, _now: i64) -> Outcome {
    match key.code {
        KeyCode::Esc => {
            app.enter_normal_mode();
            Outcome::Continue
        }
        KeyCode::Enter => {
            if let Some(cmd) = app.selected_command() {
                app.action = Some(Action::Run(cmd.to_string()));
            }
            Outcome::Exit
        }
        KeyCode::Tab => {
            if let Some(cmd) = app.selected_command() {
                app.action = Some(Action::Edit(cmd.to_string()));
            }
            Outcome::Exit
        }
        KeyCode::Up => {
            app.move_up();
            Outcome::Continue
        }
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.move_up();
            Outcome::Continue
        }
        KeyCode::Down => {
            app.move_down();
            Outcome::Continue
        }
        KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.move_down();
            Outcome::Continue
        }
        KeyCode::Backspace => {
            app.query.pop();
            app.needs_search_refresh = true;
            app.recompute();
            Outcome::Continue
        }
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.query.push(c);
            app.needs_search_refresh = true;
            app.recompute();
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

fn handle_history_normal_key(key: KeyEvent, app: &mut App) -> Outcome {
    match key.code {
        KeyCode::Char('?') => {
            app.show_help = true;
            Outcome::Continue
        }
        KeyCode::Char(':') => {
            app.open_cmdline();
            Outcome::Continue
        }
        KeyCode::Char('i') | KeyCode::Char('/') => {
            app.enter_insert_mode();
            Outcome::Continue
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_down();
            Outcome::Continue
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_up();
            Outcome::Continue
        }
        KeyCode::Char('d') => {
            app.begin_delete_confirm_history();
            Outcome::Continue
        }
        KeyCode::Char('e') => {
            app.begin_edit_history();
            Outcome::Continue
        }
        KeyCode::Enter => {
            if let Some(cmd) = app.selected_command() {
                app.action = Some(Action::Run(cmd.to_string()));
            }
            Outcome::Exit
        }
        KeyCode::Char('q') | KeyCode::Esc => {
            app.action = None;
            Outcome::Exit
        }
        _ => Outcome::Continue,
    }
}

fn handle_ws_key(key: KeyEvent, app: &mut App) -> Outcome {
    match key.code {
        KeyCode::Tab => {
            app.toggle_ws_pane();
            return Outcome::Continue;
        }
        KeyCode::Esc => {
            return Outcome::Exit;
        }
        _ => {}
    }

    match app.ws_pane {
        WsPane::List => handle_ws_list_key(key, app),
        WsPane::Commands => handle_ws_commands_key(key, app),
    }
}

fn handle_ws_list_key(key: KeyEvent, app: &mut App) -> Outcome {
    match key.code {
        KeyCode::Enter => {
            app.begin_replay_confirm();
            Outcome::Continue
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.ws_move_up();
            Outcome::Continue
        }
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.ws_move_up();
            Outcome::Continue
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.ws_move_down();
            Outcome::Continue
        }
        KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.ws_move_down();
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

fn handle_ws_commands_key(key: KeyEvent, app: &mut App) -> Outcome {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            app.ws_cmd_move_up();
            Outcome::Continue
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.ws_cmd_move_down();
            Outcome::Continue
        }
        KeyCode::Char('d') => {
            app.begin_delete_confirm_ws();
            Outcome::Continue
        }
        KeyCode::Char('e') => {
            app.begin_edit_ws();
            Outcome::Continue
        }
        _ => Outcome::Continue,
    }
}

#[cfg(test)]
mod tests;

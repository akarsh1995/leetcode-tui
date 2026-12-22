use leetcode_tui_config::{key::Key, utils::get_config_file_path};
use leetcode_tui_core::content::Focus;
use leetcode_tui_core::emit;

use crate::ctx::Ctx;

pub struct Executor;

impl Executor {
    pub fn handle(cx: &mut Ctx, key: Key) -> bool {
        if matches!(key, Key::Char('?')) {
            return cx.help.toggle();
        }

        // open config file
        if matches!(key, Key::Char('c')) && !cx.input.visible {
            emit!(Open(get_config_file_path()));
            return false;
        }

        if cx.help.is_visible() {
            return match key {
                Key::Down | Key::Char('j') => cx.help.next(),
                Key::Up | Key::Char('k') => cx.help.previous(),
                Key::Char('?') | Key::Esc => cx.help.toggle(),
                Key::Enter => {
                    cx.help.toggle()
                    //TODO: emit key event
                    // emit!(Key());
                }
                _ => false,
            };
        }

        if cx.popup.visible {
            return match key {
                Key::Enter | Key::Esc => cx.popup.toggle(),
                Key::Up | Key::Char('k') => cx.popup.scroll_up(),
                Key::Down | Key::Char('j') => cx.popup.scroll_down(),
                _ => false,
            };
        }

        if cx.select_popup.visible {
            return match key {
                Key::Enter => cx.select_popup.close(),
                Key::Esc => cx.select_popup.close_unselected(),
                Key::Up | Key::Char('k') => cx.select_popup.prev_item(),
                Key::Down | Key::Char('j') => cx.select_popup.next_item(),
                _ => false,
            };
        }

        if cx.input.visible {
            return match key {
                Key::Esc => cx.input.close(),
                Key::Char(c) => cx.input.char(c),
                Key::Backspace => cx.input.remove_char(),
                Key::Up | Key::Down => {
                    cx.input.close();
                    leetcode_tui_core::emit!(Key(key.into()));
                    true
                }
                _ => false,
            };
        }

        if cx.content.get_questions().is_stats_visible() {
            return match key {
                Key::Char('T') => cx.content.get_topic_mut().prev_topic(),
                Key::Char('t') => cx.content.get_topic_mut().next_topic(),
                Key::Ctrl('s') | Key::Esc | Key::Enter => {
                    cx.content.get_questions_mut().toggle_stats()
                }
                _ => false,
            };
        }

        if cx.content.is_visible() {
            if matches!(key, Key::Char('g')) {
                if cx.pending_g {
                    cx.pending_g = false;
                    return match cx.content.focus() {
                        Focus::Topic => cx.content.get_topic_mut().first_topic(),
                        Focus::Question => cx.content.get_questions_mut().first_ques(),
                    };
                }
                cx.pending_g = true;
                return false;
            }
            cx.pending_g = false;

            return match key {
                Key::Char('h') => cx.content.focus_topic(),
                Key::Char('l') => cx.content.focus_question(),
                Key::Char('T') => cx.content.get_topic_mut().prev_topic(),
                Key::Char('t') => cx.content.get_topic_mut().next_topic(),
                Key::Char('d') => cx.content.get_questions().toggle_daily_question(),
                Key::Char('e') => cx.content.get_questions_mut().solve_for_language(),
                Key::Up | Key::Char('k') => match cx.content.focus() {
                    Focus::Topic => cx.content.get_topic_mut().prev_topic(),
                    Focus::Question => cx.content.get_questions_mut().prev_ques(),
                },
                Key::Down | Key::Char('j') => match cx.content.focus() {
                    Focus::Topic => cx.content.get_topic_mut().next_topic(),
                    Focus::Question => cx.content.get_questions_mut().next_ques(),
                },
                Key::Char('G') => match cx.content.focus() {
                    Focus::Topic => cx.content.get_topic_mut().last_topic(),
                    Focus::Question => cx.content.get_questions_mut().last_ques(),
                },
                Key::Char('r') => cx.content.get_questions_mut().rand_ques(),
                Key::Enter => cx.content.get_questions_mut().show_question_content(),
                Key::Char('R') => cx.content.get_questions_mut().run_solution(),
                Key::Char('s') => cx.content.get_questions_mut().submit_solution(),
                Key::Ctrl('s') => cx.content.get_questions_mut().toggle_stats(),
                Key::Char('/') => cx.content.get_questions_mut().toggle_search(),
                Key::Tab => cx.content.get_questions_mut().toggle_difficulty(),
                Key::Char('v') => cx.content.get_questions_mut().toggle_solved_filter(),
                Key::Char('`') => cx.content.get_questions_mut().rotate_sorting_fn(),
                Key::Char('q') => {
                    emit!(Quit);
                    false
                }
                Key::Char('*') => {
                    emit!(SyncDb);
                    true
                }
                Key::Char('L') => {
                    emit!(Login);
                    true
                }
                _ => false,
            };
        }
        false
    }
}

pub(crate) mod filters;
pub(super) mod sol_dir;
pub(crate) mod sorters;
mod stats;
use crate::utils::string_ops::replace_script_tags;
use crate::SendError;
use crate::{emit, utils::Paginate};
use filters::{filter_by_difficulty, filter_by_text};
use html2md::parse_html;
use leetcode_core::errors::AppResult;
use leetcode_core::graphql::query::{daily_coding_challenge, RunOrSubmitCodeCheckResult};
use leetcode_core::types::language::Language;
use leetcode_core::types::run_submit_response::display::CustomDisplay;
use leetcode_core::types::run_submit_response::ParsedResponse;
use leetcode_core::{
    GQLLeetcodeRequest, QuestionContentRequest, QuestionIdRequest, RunCodeRequest,
    SubmitCodeRequest,
};
use leetcode_tui_config::log;
use leetcode_tui_db::enums::{Difficulty, SortBy};
use leetcode_tui_db::{DbQuestion, DbTopic};
use leetcode_tui_shared::layout::Window;
pub(crate) use sol_dir::init;
use sol_dir::{SolutionFile, SolutionFileManager, SOLUTION_FILE_MANAGER};
use sorters::{
    sort_by_acceptance_rate, sort_by_difficulty, sort_by_id, sort_by_likes_dislikes_ratio,
};

use stats::Stats;
use std::rc::Rc;

#[derive(Default, PartialEq, Eq)]
enum SolvedFilter {
    #[default]
    All,
    Unsolved,
    Solved,
}

pub struct Questions {
    paginate: Paginate<Rc<DbQuestion>>,
    ques_haystack: Vec<Rc<DbQuestion>>,
    needle: Option<String>,
    difficulty: Option<Difficulty>,
    sort_by: SortBy,
    solved_filter: SolvedFilter,
    show_stats: bool,
}

impl Default for Questions {
    fn default() -> Self {
        Self {
            paginate: Paginate::new(vec![]),
            needle: Default::default(),
            ques_haystack: vec![],
            show_stats: Default::default(),
            difficulty: Default::default(),
            sort_by: Default::default(),
            solved_filter: Default::default(),
        }
    }
}

impl Questions {
    pub fn prev_ques(&mut self) -> bool {
        self.paginate.prev_elem(self.widget_height())
    }

    pub fn next_ques(&mut self) -> bool {
        self.paginate.next_elem(self.widget_height())
    }

    pub fn rand_ques(&mut self) -> bool {
        self.paginate.rand_elem(self.widget_height())
    }

    pub fn window(&self) -> &[Rc<DbQuestion>] {
        self.paginate.window(self.widget_height())
    }

    pub fn hovered(&self) -> Option<&Rc<DbQuestion>> {
        self.paginate.hovered()
    }

    pub fn set_adhoc(&mut self, question: DbQuestion) -> bool {
        if let Some(id) = self.ques_haystack.iter().position(|x| x.id == question.id) {
            self.needle = None;
            self.filter_questions();
            self.paginate.set_element_by_index(id, self.widget_height());
            return true;
        } else {
            emit!(Popup(
                "Adhoc question not found",
                vec![format!(
                    "Question not found with id={}, title={}",
                    question.id, question.title
                )]
            ));
        };
        return false;
    }

    fn widget_height(&self) -> usize {
        let window = Window::default();
        let height = window.root.center_layout.question.inner.height;
        height as usize
    }
}

impl Questions {
    async fn get_question_content(slug: &str) -> Vec<String> {
        let qc = QuestionContentRequest::new(slug.to_string());
        if let Ok(content) = qc.send().await.emit_if_error() {
            let lines = content
                .data
                .question
                .html_to_text()
                .lines()
                .map(|l| replace_script_tags(l))
                .collect::<Vec<String>>();
            return lines;
        }
        return vec!["".into()];
    }

    pub fn show_question_content(&self) -> bool {
        if let Some(_hovered) = self.hovered() {
            let slug = _hovered.title_slug.clone();
            let title = _hovered.title.clone();
            tokio::spawn(async move {
                let lines = Self::get_question_content(slug.as_str()).await;
                emit!(Popup(title, lines));
            });
        } else {
            log::debug!("hovered question is none");
        }
        true
    }

    pub fn run_solution(&self) -> bool {
        self._run_solution(false)
    }

    pub fn submit_solution(&self) -> bool {
        self._run_solution(true)
    }

    pub fn get_solution_language_list<'a>(
        question_id: String,
    ) -> Result<Vec<Language>, crate::errors::CoreError> {
        SolutionFileManager::get_instance()
            .get_available_languages(question_id.as_str())
            .map(|x| x.into_iter().map(|x| x.clone()).collect())
    }

    fn _run_solution(&self, is_submit: bool) -> bool {
        if let Some(_hovered) = self.hovered() {
            let mut cloned_quest = _hovered.as_ref().clone();
            let id = _hovered.id.to_string();

            // get solution language list
            if let Ok(lang_refs) = Self::get_solution_language_list(id.clone()).emit_if_error() {
                let cloned_langs = lang_refs.iter().map(|v| v.to_string()).collect();
                tokio::spawn(async move {
                    // popup that gets the input for language to run solution in
                    if let Some(selected_lang) =
                        emit!(SelectPopup("Available solutions in", cloned_langs)).await
                    {
                        // fetch solution content
                        let selected_sol_file = SolutionFileManager::get_instance()
                            .get_solution_file(id.as_str(), selected_lang)
                            .cloned();

                        if let Ok(f) = selected_sol_file.emit_if_error() {
                            let request = if is_submit {
                                Self::send_http_request_to_submit_solved_question(&f).await
                            } else {
                                Self::send_http_request_to_run_solved_question(&f).await
                            };

                            if let Ok(response) = request.emit_if_error() {
                                if let Ok(update_result) =
                                    cloned_quest.mark_attempted().emit_if_error()
                                {
                                    // when solution is just run against sample cases
                                    if update_result.is_some() {
                                        // fetches latest result from db
                                        emit!(QuestionUpdate);
                                    }
                                }

                                if is_submit {
                                    let is_submission_accepted =
                                        matches!(response, ParsedResponse::SubmitAccepted(..));
                                    if is_submission_accepted {
                                        if let Ok(update_result) =
                                            cloned_quest.mark_accepted().emit_if_error()
                                        {
                                            // when solution is accepted
                                            if update_result.is_some() {
                                                // fetches latest result from db
                                                emit!(QuestionUpdate);
                                            }
                                        };
                                    }
                                }

                                emit!(Popup(response.get_display_lines()));
                            }
                        }
                    }
                });
            }
        }
        false
    }

    async fn send_http_request_to_submit_solved_question(
        f: &SolutionFile,
    ) -> AppResult<ParsedResponse> {
        let solution_text = f.read_contents().await.expect("Cannot read file contents");
        let question_id = Self::get_internal_question_id(&f.title_slug).await?;
        SubmitCodeRequest::new(
            f.language.clone(),
            question_id,
            solution_text,
            f.title_slug.clone(),
        )
        .poll_check_response()
        .await
    }

    async fn send_http_request_to_run_solved_question(
        f: &SolutionFile,
    ) -> AppResult<ParsedResponse> {
        let solution_text = f.read_contents().await.expect("Cannot read file contents");
        let question_id = Self::get_internal_question_id(&f.title_slug).await?;
        let mut run_code_req = RunCodeRequest::new(
            f.language.clone(),
            None,
            question_id,
            solution_text,
            f.title_slug.clone(),
        );
        run_code_req.set_sample_test_cases_if_none().await?;
        run_code_req.poll_check_response().await
    }

    /// LeetCode's run/submit endpoints expect the internal `questionId`
    /// (`2524` for 2441), not the frontend id shown in the URL and filename.
    async fn get_internal_question_id(slug: &str) -> AppResult<String> {
        Ok(QuestionIdRequest::new(slug.to_string())
            .send()
            .await?
            .data
            .question
            .question_id)
    }

    pub fn solve_for_language(&self) -> bool {
        if let Some(_hovered) = self.hovered() {
            let slug = _hovered.title_slug.clone();
            tokio::spawn(async move {
                if let Ok(editor_data) = leetcode_core::EditorDataRequest::new(slug)
                    .send()
                    .await
                    .emit_if_error()
                {
                    if let Some(selected) = emit!(SelectPopup(
                        "Select Language",
                        editor_data
                            .get_languages()
                            .iter()
                            .map(|l| l.to_string())
                            .collect()
                    ))
                    .await
                    {
                        let selected_lang = editor_data.get_languages()[selected];
                        let editor_content = editor_data.get_editor_data_by_language(selected_lang);
                        let question_content = editor_data.data.question.content.as_str();

                        if let Ok(file_name) =
                            editor_data.get_filename(selected_lang).emit_if_error()
                        {
                            if let Some(e_data) = editor_content {
                                let file_contents = format!(
                                    "{}\n\n\n{}",
                                    selected_lang.comment_text(&replace_script_tags(&parse_html(
                                        question_content
                                    ))),
                                    e_data
                                );
                                if let Ok(written_path) = SOLUTION_FILE_MANAGER
                                    .get()
                                    .unwrap()
                                    .write()
                                    .unwrap()
                                    .create_solution_file(
                                        file_name.as_str(),
                                        file_contents.as_str(),
                                    )
                                    .emit_if_error()
                                {
                                    emit!(Open(written_path));
                                }
                            };
                        };
                    } else {
                        log::info!("quitting popup unselected");
                    }
                }
            });
        }
        false
    }

    pub fn set_questions(&mut self, questions: Vec<DbQuestion>) {
        self.ques_haystack = questions.into_iter().map(Rc::new).collect();
        self.ques_haystack.sort();
        self.sort();
        self.filter_questions();
    }

    pub fn add_question(&mut self, question: DbQuestion) {
        self.ques_haystack.push(Rc::new(question));
    }

    pub fn toggle_daily_question(&self) -> bool {
        tokio::spawn(async move {
            let daily_challenge_question = daily_coding_challenge::Query::new()
                .send()
                .await
                .emit_if_error()
                .unwrap();

            let mut db_question: DbQuestion = daily_challenge_question
                .data
                .active_daily_coding_challenge_question
                .question
                .try_into()
                .emit_if_error()
                .unwrap();

            db_question.save_to_db().unwrap();
            emit!(Topic(DbTopic { slug: "all".into() }));
            emit!(AdhocQuestion(db_question));
        });
        false
    }
}

impl Questions {
    pub fn toggle_search(&mut self) -> bool {
        let existing_needle = self.needle.clone();
        tokio::spawn(async move {
            let mut rx = emit!(Input(existing_needle));
            while let Some(maybe_needle) = rx.recv().await {
                if let Some(needle) = maybe_needle {
                    emit!(QuestionFilter(Some(needle)));
                } else {
                    break;
                }
            }
        });
        false
    }

    pub fn toggle_difficulty(&mut self) -> bool {
        match self.difficulty {
            Some(Difficulty::Easy) => self.difficulty = Some(Difficulty::Medium),
            Some(Difficulty::Medium) => self.difficulty = Some(Difficulty::Hard),
            Some(Difficulty::Hard) => self.difficulty = None,
            None => self.difficulty = Some(Difficulty::Easy),
        }
        self.filter_questions();
        return true;
    }

    pub fn toggle_solved_filter(&mut self) -> bool {
        self.solved_filter = match self.solved_filter {
            SolvedFilter::All => SolvedFilter::Unsolved,
            SolvedFilter::Unsolved => SolvedFilter::Solved,
            SolvedFilter::Solved => SolvedFilter::All,
        };
        self.filter_questions();
        true
    }

    pub fn filter_by(&mut self, string: Option<String>) {
        if string == Some("".to_string()) {
            return;
        }

        if self.needle != string {
            self.needle = string;
            self.filter_questions();
        }
    }

    fn filter_questions(&mut self) {
        let quests: Vec<Rc<DbQuestion>> = self
            .ques_haystack
            .iter()
            .filter(|q| {
                let mut should_be_selected = true;

                if let Some(needle) = self.needle.as_ref() {
                    should_be_selected &= filter_by_text(q, &needle);
                }

                if let Some(diff) = self.difficulty.as_ref() {
                    should_be_selected &= filter_by_difficulty(q, diff);
                }

                match self.solved_filter {
                    SolvedFilter::All => {}
                    SolvedFilter::Unsolved => {
                        should_be_selected &= q.status.as_deref() != Some("ac")
                    }
                    SolvedFilter::Solved => should_be_selected &= q.status.as_deref() == Some("ac"),
                }

                should_be_selected
            })
            .cloned()
            .collect();

        self.paginate.update_list(quests);
    }

    pub fn rotate_sorting_fn(&mut self) -> bool {
        match self.sort_by {
            SortBy::Id => self.sort_by = SortBy::Difficulty,
            SortBy::Difficulty => self.sort_by = SortBy::LikesDislikesRatio,
            SortBy::LikesDislikesRatio => self.sort_by = SortBy::AcceptanceRate,
            SortBy::AcceptanceRate => self.sort_by = SortBy::Id,
        }
        self.sort();
        self.filter_questions();
        true
    }

    pub fn sort(&mut self) {
        match &self.sort_by {
            SortBy::Difficulty => sort_by_difficulty(&mut self.ques_haystack),
            SortBy::LikesDislikesRatio => sort_by_likes_dislikes_ratio(&mut self.ques_haystack),
            SortBy::Id => sort_by_id(&mut self.ques_haystack),
            SortBy::AcceptanceRate => sort_by_acceptance_rate(&mut self.ques_haystack),
        }
    }

    pub fn get_question_difficulty_level(&self) -> Option<&Difficulty> {
        self.difficulty.as_ref()
    }

    pub fn get_question_sort_by(&self) -> &SortBy {
        &self.sort_by
    }
}

impl Questions {
    pub fn get_stats(&self) -> Stats<'_> {
        Stats::new(&self.ques_haystack)
    }

    pub fn toggle_stats(&mut self) -> bool {
        self.show_stats = !self.show_stats;
        true
    }

    pub fn is_stats_visible(&self) -> bool {
        self.show_stats
    }
}

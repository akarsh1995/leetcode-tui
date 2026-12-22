pub mod question;
use question::Questions;
use topic::Topic;

pub mod topic;

pub mod questions {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Topic,
    Question,
}

pub struct MainContent {
    topic: Topic,
    questions: Questions,
    visible: bool,
    focus: Focus,
}

impl MainContent {
    pub fn is_visible(&self) -> bool {
        self.visible
    }
}

impl MainContent {
    pub async fn new() -> Self {
        Self {
            topic: Topic::new().await,
            questions: Default::default(),
            visible: true,
            focus: Focus::Question,
        }
    }

    pub fn focus(&self) -> Focus {
        self.focus
    }

    pub fn focus_topic(&mut self) -> bool {
        let changed = self.focus != Focus::Topic;
        self.focus = Focus::Topic;
        changed
    }

    pub fn focus_question(&mut self) -> bool {
        let changed = self.focus != Focus::Question;
        self.focus = Focus::Question;
        changed
    }

    pub fn get_topic_mut(&mut self) -> &mut Topic {
        &mut self.topic
    }

    pub fn get_topic(&self) -> &Topic {
        &self.topic
    }

    pub fn get_questions_mut(&mut self) -> &mut Questions {
        &mut self.questions
    }

    pub fn get_questions(&self) -> &Questions {
        &self.questions
    }
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub question_id: String,
}

#[derive(Debug, Deserialize)]
pub struct Data {
    pub question: Question,
}

#[derive(Debug, Deserialize)]
pub struct Root {
    pub data: Data,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_question_id_response() {
        let json = r#"
        {
            "data": {
                "question": {
                    "questionId": "2524"
                }
            }
        }
        "#;
        let root: Root = serde_json::from_str(json).unwrap();
        assert_eq!(root.data.question.question_id, "2524");
    }
}

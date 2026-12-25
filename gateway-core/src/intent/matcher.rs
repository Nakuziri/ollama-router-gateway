use crate::errors::Result;

pub enum Intent {
    Coding,
    Creative,
    Chat,
    Unknown,
}

pub fn match_intent(prompt: &str) -> Intent {
    let prompt_lower = prompt.to_lowercase();
    if prompt_lower.contains("code") || prompt_lower.contains("python") || prompt_lower.contains("write a function") {
        Intent::Coding
    } else if prompt_lower.contains("story") || prompt_lower.contains("poem") || prompt_lower.contains("creative") {
        Intent::Creative
    } else if prompt_lower.contains("hello") || prompt_lower.contains("who are you") {
        Intent::Chat
    } else {
        Intent::Unknown
    }
}

pub fn get_recommended_model(intent: Intent) -> String {
    match intent {
        Intent::Coding => "codellama".to_string(),
        Intent::Creative => "llama3".to_string(),
        Intent::Chat => "llama3".to_string(),
        Intent::Unknown => "llama3".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_intent_coding() {
        assert!(matches!(match_intent("Write a python function for sorting"), Intent::Coding));
    }

    #[test]
    fn test_match_intent_creative() {
        assert!(matches!(match_intent("Write a poem about the sea"), Intent::Creative));
    }

    #[test]
    fn test_match_intent_chat() {
        assert!(matches!(match_intent("Hello there"), Intent::Chat));
    }

    #[test]
    fn test_get_recommended_model() {
        assert_eq!(get_recommended_model(Intent::Coding), "codellama");
        assert_eq!(get_recommended_model(Intent::Creative), "llama3");
        assert_eq!(get_recommended_model(Intent::Chat), "llama3");
        assert_eq!(get_recommended_model(Intent::Unknown), "llama3");
    }
}

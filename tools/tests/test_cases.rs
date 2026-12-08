use serde_json::{Value, json};

struct TestCase {
    state: Value,
    extraction_role: &str,
    extraction_type: TemporalExpression,
    expected: Option<()>,
}

impl TestCase {
    fn new(state: Value, role: &str) -> TestCase {
        TestCase {
            state,
            extraction_role: role,
            extraction_type: (),
            expected: None,
        }
    }
}

pub fn test_cases() -> Vec<TestCase> {
    vec![
        TestCase::new(
            json!([
                {"user": "Dr Anuj will not come this week, cancel all of his appointments this week"},
            ]),
            "Dr Anuj's appointment cancellation",
        ),
        TestCase::new(
            json!([
                {"user": "I want to set calendar for Dr Anuj"},
                {"agent": "Does he follow a regular schedule, or can you provide the exact dates he will be visiting?"},
                {"user": "He comes every Monday and Tuesday"},
            ]),
            "Dr Anuj's calendar update",
        ),
        TestCase::new(
            json!([
                {"user": "I want to set up the calendar for Dr Anuj"},
                {"agent": "Does he follow a regular schedule, or can you provide the exact dates he will be visiting?"},
                {"user": "He comes every Monday and Tuesday"},
                {"agent": "What hours is he usually available on those days?"},
                {"user": "on Monday he comes at 10 am to 12 pm and after launch 2 pm to 5 pm on Tuesday only the morning section"}
            ]),
            "Dr Anuj's calendar update",
        ),
        TestCase::new(
            json!([
                {"user": "I want to set up the calendar for Dr Anuj"},
                {"agent": "When will he be visiting?"},
                {"user": "He will start visiting two days after the clinic inauguration and will be available every Monday and Tuesday."},
            ]),
            "Dr Anuj's calendar update",
        ),
        TestCase::new(
            json!([
                {"user": "I want to set up the calendar for Dr Anuj"},
                {"agent": "When will he be visiting?"},
                {"user": "He will start visiting two days after the clinic inauguration and will be available every Monday and Tuesday."},
                {"agent": "What hours will he be available on those days?"},
                {"user": "From an hour after the clinic opens until 30 minutes before lunch."}
            ]),
            "Dr Anuj's calendar update",
        ),
    ]
}

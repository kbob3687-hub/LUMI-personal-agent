use lumi::chat::*;
use lumi::journal::{Journal, NOTE_LIMIT};
use lumi::motion::Act;
#[test]
fn no_ordinary_chat_in_journal_or_model_request() {
    let mut j = Journal::default();
    offline(&mut j, "private-not-saved", Act::Sit, 11, 0);
    offline(&mut j, "记住 栗子喜欢听雨声", Act::Sit, 11, 0);
    offline(&mut j, "请记住 我喜欢蓝色", Act::Sit, 11, 0);
    assert_eq!(j.notes.items().len(), 2);
    let a = offline(&mut j, "还记得栗子吗", Act::Sit, 11, 0);
    assert!(a.text.contains("雨声"));
    j.learning.authorize("local-test.exe,secret.exe").unwrap();
    let bytes = serde_json::to_vec(&j).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("private-not-saved"));
    let mut back = Journal::decode(&bytes).unwrap();
    let out = request_body("test-model", "这是我的问题").unwrap();
    let serialized = String::from_utf8_lossy(&out);
    for word in [
        "栗子",
        "雨声",
        "secret.exe",
        "蓝色",
        "learning",
        "access",
        "private-not-saved",
    ] {
        assert!(!serialized.contains(word));
    }
    let body: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(body["messages"].as_array().unwrap().len(), 2);
    assert_eq!(body["messages"][1]["content"], "这是我的问题");
    assert!(back.notes.forget(0));
    back.notes.clear();
    assert!(back.notes.items().is_empty());
}
#[test]
fn local_consent_never_means_remote_consent() {
    for input in [
        "https://example.org",
        "http://localhost:11434",
        "http://[::1]",
        "http://127.0.0.1@remote.test/",
        "http://127.0.0.1.evil.test",
        "http://127.0.0.1:8080/?secret=1",
        "http://127.0.0.1:0",
        "http://127.0.0.1/../other",
        "http://127.0.0.1:8080\\@remote.test",
        "http://2130706433",
    ] {
        assert!(Destination::parse(Mode::Local, input).is_err(), "{input}");
    }
    for input in [
        "http://example.org",
        "https://example.org/#token",
        "https://user:pass@example.org/",
        "https://a.test/?data=x",
        "https://example.org:70000",
        "https://a.test/\r\n",
    ] {
        assert!(Destination::parse(Mode::Cloud, input).is_err(), "{input}");
    }
    let local = Destination::parse(Mode::Local, "http://127.0.0.1:11434/v1").unwrap();
    assert_eq!(local.port, 11434);
    assert_eq!(local.path, "/v1/chat/completions");
    assert!(!local.tls);
    for (mode, url, path) in [
        (
            Mode::Local,
            "http://127.0.0.1:8080/chat/completions/",
            "/chat/completions",
        ),
        (
            Mode::Cloud,
            "https://service.test/chat/completions",
            "/chat/completions",
        ),
        (Mode::Cloud, "https://service.test", "/v1/chat/completions"),
        (
            Mode::Cloud,
            "https://service.test/compat/v2/",
            "/compat/v2/chat/completions",
        ),
    ] {
        assert_eq!(Destination::parse(mode, url).unwrap().path, path);
    }
    assert!(Destination::parse(Mode::Offline, "https://example.org").is_err());
    let cloud = Destination::parse(
        Mode::Cloud,
        "https://service.test/custom/v1/chat/completions",
    )
    .unwrap();
    assert_eq!(cloud.path, "/custom/v1/chat/completions");
    assert!(cloud.tls);
    assert!(
        Provider::new(
            Mode::Cloud,
            "https://service.test",
            "abc",
            "x\r\nMalicious: yes".to_string().into()
        )
        .is_err()
    );
}
#[test]
fn bounded_input_and_failure_modes() {
    let mut j = Journal::default();
    for i in 0..NOTE_LIMIT {
        j.notes.remember(&format!("第 {i} 条")).unwrap();
    }
    assert!(j.notes.remember("溢出").is_err());
    assert!(j.notes.remember("第 0 条").is_ok());
    assert!(j.notes.remember(&"长".repeat(122)).is_err());
    assert!(request_body("m", &"z".repeat(1201)).is_err());
    assert!(Journal::decode(b"{bad").is_err());
    assert!(Journal::decode(br#"{"version":2}"#).is_err());
    assert!(parse_reply(br#"{"choices":[]}"#).is_err());
    assert_eq!(
        parse_reply(br#"{"choices":[{"message":{"content":"hello"}}]}"#).unwrap(),
        "hello"
    );
    assert!(parse_reply(&vec![0; 262145]).is_err());
}
#[test]
fn a_statement_or_an_affectionate_greeting_does_not_expose_an_unrelated_note() {
    let mut j = Journal::default();
    offline(&mut j, "记住 桔梗花", Act::Sit, 7, 0);
    for question in ["我叫小青", "我喜欢你", "你喜欢什么", "还记得火锅吗"] {
        let a = offline(&mut j, question, Act::Sit, 7, 0);
        assert!(!a.text.contains("桔梗"), "{question}");
    }
    assert_eq!(
        offline(&mut j, "我喜欢你", Act::Sit, 7, 0).action,
        Some(Act::Pet)
    );
    assert!(
        offline(&mut j, "记住了吗？", Act::Sit, 7, 0)
            .text
            .contains("桔梗")
    );
    assert_eq!(j.notes.items().len(), 1);
}

#[test]
fn previous_turns_are_bounded_local_only_and_tied_to_one_explicit_target() {
    let local = |port, model: &str| {
        Provider::new(
            Mode::Local,
            &format!("http://127.0.0.1:{port}/v1"),
            model,
            Default::default(),
        )
        .unwrap()
    };
    let a = local(1234, "one");
    let cloud = Provider::new(
        Mode::Cloud,
        "https://service.example/v1",
        "one",
        Default::default(),
    )
    .unwrap();
    let mut ctx = LocalContext::default();
    ctx.completed(&a, "before", "never");
    assert!(ctx.enable(&a));
    for i in 0..6 {
        ctx.completed(&a, &format!("question{i}"), "local-secret");
    }
    assert_eq!(ctx.turns(), 3);
    let body = ctx.body(&a, "hi").unwrap();
    let msg: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(msg["messages"].as_array().unwrap().len(), 8);
    assert_eq!(msg["messages"][1]["content"], "question3");
    for other in [&cloud, &local(1235, "one"), &local(1234, "two")] {
        let body = ctx.body(other, "hello").unwrap();
        assert_eq!(
            body.as_slice(),
            request_body(&other.model, "hello").unwrap().as_slice()
        );
    }
    ctx.completed(&a, &"w".repeat(1200), &"x".repeat(4000));
    ctx.completed(&a, &"y".repeat(1200), &"z".repeat(4000));
    assert_eq!(ctx.turns(), 1);
    assert!(!ctx.enable(&cloud));
    assert!(!ctx.enabled());
    assert_eq!(ctx.turns(), 0);
}

#[test]
fn greeting_uses_only_an_explicit_local_name_and_forgetting_removes_it() {
    let mut j = Journal::default();
    offline(&mut j, "叫我 雨栗", Act::Sit, 12, 0);
    assert!(j.notes.nickname().is_none());
    offline(&mut j, "记住 叫我 雨栗", Act::Sit, 12, 0);
    assert_eq!(j.notes.nickname(), Some("雨栗"));
    offline(&mut j, "记住 我喜欢桂花", Act::Sit, 12, 0);
    for q in ["你好 LUMI", "我叫什么名字？", "你还记得我吗"] {
        assert!(offline(&mut j, q, Act::Sit, 12, 0).text.contains("雨栗"));
    }
    assert!(
        !offline(&mut j, "还记得我的生日吗？", Act::Sit, 12, 0)
            .text
            .contains("桂花")
    );
    assert_eq!(j.notes.items().len(), 2);
    assert!(j.notes.forget(1));
    assert!(j.notes.nickname().is_none());
    assert!(
        !offline(&mut j, "你好", Act::Sit, 12, 0)
            .text
            .contains("雨栗")
    );
}

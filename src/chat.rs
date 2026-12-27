//! Local intent replies, single-message cloud requests and optional short
//! conversations bound to one local model. No journal enters the wire encoder.
use crate::{journal::Journal, motion::Act};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use zeroize::Zeroizing;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Offline,
    Local,
    Cloud,
}
impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Offline => "离线陪伴",
            Self::Local => "本机模型",
            Self::Cloud => "云端模型",
        }
    }
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Destination {
    pub host: String,
    pub port: u16,
    pub path: String,
    pub tls: bool,
}
impl Destination {
    pub fn parse(mode: Mode, endpoint: &str) -> Result<Self, &'static str> {
        // Only permit ordinary padding. Stripping CR/LF here would silently
        // accept a malformed endpoint copied into a configuration field.
        let e = endpoint.trim_matches(' ');
        if mode == Mode::Offline {
            return Err("离线模式不会连接模型。");
        }
        if e.len() > 300
            || !e.is_ascii()
            || e.chars().any(|c| c.is_control() || c.is_whitespace())
            || e.contains(['@', '?', '#', '%', '\\'])
            || e.contains("..")
        {
            return Err("地址不能包含账号、参数、转义符或空格。");
        }
        let tls = mode == Mode::Cloud;
        let raw = if tls {
            e.strip_prefix("https://")
                .ok_or("云端只允许 HTTPS 地址。")?
        } else {
            e.strip_prefix("http://")
                .ok_or("本机只允许 http://127.0.0.1 加端口。")?
        };
        let (authority, suffix) = raw.split_once('/').unwrap_or((raw, ""));
        let (host, port) = if let Some((h, p)) = authority.split_once(':') {
            if !p.bytes().all(|x| x.is_ascii_digit()) {
                return Err("端口只能包含数字。");
            }
            let port = p
                .parse::<u16>()
                .map_err(|_| "端口需要是 1 到 65535 之间的数字。")?;
            if port == 0 {
                return Err("端口不能为 0。");
            }
            (h, port)
        } else {
            (authority, if tls { 443 } else { 80 })
        };
        if !tls && host != "127.0.0.1" {
            return Err("本机连接仅支持 127.0.0.1，其他地址需单独授权云端。");
        }
        if tls
            && (!host.contains('.')
                || host.starts_with('.')
                || host.ends_with('.')
                || host.split('.').any(|s| {
                    s.is_empty()
                        || s.starts_with('-')
                        || s.ends_with('-')
                        || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                }))
        {
            return Err("请输入有效的 HTTPS 服务域名。");
        }
        if !suffix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
        {
            return Err("模型路径含不支持的字符。");
        }
        let suffix = suffix.trim_end_matches('/');
        let path = if suffix.is_empty() {
            "/v1/chat/completions".to_string()
        } else if suffix == "chat/completions" || suffix.ends_with("/chat/completions") {
            format!("/{suffix}")
        } else {
            format!("/{suffix}/chat/completions")
        };
        Ok(Self {
            host: host.to_lowercase(),
            port,
            path,
            tls,
        })
    }
}

pub struct Provider {
    pub destination: Destination,
    pub model: String,
    pub token: Zeroizing<String>,
}
impl Provider {
    pub fn new(
        mode: Mode,
        url: &str,
        model: &str,
        key: Zeroizing<String>,
    ) -> Result<Self, &'static str> {
        let destination = Destination::parse(mode, url)?;
        if model.trim().is_empty() || model.len() > 140 || model.chars().any(char::is_control) {
            return Err("请填写模型服务中实际可用的模型名。");
        }
        if key.len() > 1024 || !key.bytes().all(|c| c.is_ascii_graphic()) {
            return Err("密钥含空白、换行或不支持的字符。");
        }
        Ok(Self {
            destination,
            model: model.trim().into(),
            token: key,
        })
    }
    pub fn mode(&self) -> Mode {
        if self.destination.tls {
            Mode::Cloud
        } else {
            Mode::Local
        }
    }
}
const PERSONA: &str = "你是 LUMI，一只守着星光的小狐狸。中文简洁自然，温和、好奇，认真回应眼前这一句话。你看不到电脑、文件、历史对话或用户活动，不声称能操作系统或记住信息。";
const LOCAL_PERSONA: &str = "你是 LUMI，一只守着星光的小狐狸。用自然简洁的中文，温和、好奇地回应对方。只参考随附的几轮对话。你看不到桌面、文件、用户活动和本地记忆册，不声称能操作系统或长期记住信息。";
#[derive(Clone)]
struct Pair {
    question: Zeroizing<String>,
    answer: Zeroizing<String>,
}
/// This buffer is separate even from the chat UI's transcript. It starts
/// empty at the moment of opt-in and cannot cross model, endpoint or TLS mode.
#[derive(Clone, Default)]
pub struct LocalContext {
    target: Option<(Destination, String)>,
    pairs: VecDeque<Pair>,
}
impl LocalContext {
    pub fn enable(&mut self, p: &Provider) -> bool {
        self.clear();
        if p.mode() != Mode::Local || p.destination.host != "127.0.0.1" {
            return false;
        }
        self.target = Some((p.destination.clone(), p.model.clone()));
        true
    }
    fn matches(&self, p: &Provider) -> bool {
        p.mode() == Mode::Local
            && self
                .target
                .as_ref()
                .is_some_and(|(d, m)| d == &p.destination && m == &p.model)
    }
    pub fn enabled(&self) -> bool {
        self.target.is_some()
    }
    pub fn turns(&self) -> usize {
        self.pairs.len()
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn completed(&mut self, p: &Provider, question: &str, answer: &str) {
        if !self.matches(p)
            || question.trim().is_empty()
            || answer.trim().is_empty()
            || question.chars().count() > 1200
            || answer.chars().count() > 4000
        {
            return;
        }
        self.pairs.push_back(Pair {
            question: Zeroizing::new(question.into()),
            answer: Zeroizing::new(answer.into()),
        });
        while self.pairs.len() > 3
            || self
                .pairs
                .iter()
                .map(|p| p.question.chars().count() + p.answer.chars().count())
                .sum::<usize>()
                > 6000
        {
            self.pairs.pop_front();
        }
    }
    pub fn body(&self, p: &Provider, text: &str) -> Result<Zeroizing<Vec<u8>>, &'static str> {
        if self.matches(p) {
            encode(&p.model, text, Some(&self.pairs))
        } else {
            request_body(&p.model, text)
        }
    }
}
#[derive(Serialize)]
struct WireMessage<'a> {
    role: &'static str,
    content: &'a str,
}
#[derive(Serialize)]
struct Body<'a> {
    model: &'a str,
    stream: bool,
    messages: Vec<WireMessage<'a>>,
}
pub fn request_body(model: &str, text: &str) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    encode(model, text, None)
}
fn encode(
    model: &str,
    text: &str,
    turns: Option<&VecDeque<Pair>>,
) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    if text.trim().is_empty() || text.chars().count() > 1200 {
        return Err("每次可以说 1 至 1200 个字。");
    }
    let mut messages = vec![WireMessage {
        role: "system",
        content: if turns.is_some() {
            LOCAL_PERSONA
        } else {
            PERSONA
        },
    }];
    if let Some(turns) = turns {
        for t in turns {
            messages.push(WireMessage {
                role: "user",
                content: &t.question,
            });
            messages.push(WireMessage {
                role: "assistant",
                content: &t.answer,
            });
        }
    }
    messages.push(WireMessage {
        role: "user",
        content: text,
    });
    let body = Body {
        model,
        stream: false,
        messages,
    };
    serde_json::to_vec(&body)
        .map(Zeroizing::new)
        .map_err(|_| "暂时无法整理这条消息。")
}
#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}
#[derive(Deserialize)]
struct Choice {
    message: Content,
}
#[derive(Deserialize)]
struct Content {
    content: String,
}
pub fn parse_reply(bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.len() > 256 * 1024 {
        return Err("回复超过 256 KB，已停止读取。");
    }
    let result: Completion = serde_json::from_slice(bytes)
        .map_err(|_| "服务返回的内容不符合 Chat Completions 格式。")?;
    let msg = result
        .choices
        .into_iter()
        .next()
        .ok_or("服务没有返回可显示的回答。")?
        .message
        .content;
    let content: String = msg
        .trim()
        .chars()
        .filter(|&c| c == '\n' || !c.is_control())
        .take(4000)
        .collect();
    if content.is_empty() {
        Err("服务返回了空消息。")
    } else {
        Ok(content)
    }
}

pub struct Answer {
    pub text: String,
    pub action: Option<Act>,
    pub changed: bool,
}
impl Answer {
    fn say(text: impl Into<String>, action: Option<Act>) -> Self {
        Self {
            text: text.into(),
            action,
            changed: false,
        }
    }
}
pub fn offline(j: &mut Journal, raw: &str, act: Act, hour: u8, serial: usize) -> Answer {
    use Act::*;
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    let asks_memory = has(&["记住了没", "记住了吗", "记住什么", "记住了什么", "记住哪些"]);
    if !asks_memory
        && let Some(q) = trimmed
            .strip_prefix("记住")
            .or_else(|| trimmed.strip_prefix("请记住"))
    {
        let note = q.trim_start_matches(['：', ':', '，', ',', ' ']);
        return match j.notes.remember(note) {
            Ok(()) => Answer {
                text: crate::journal::Notes::nickname_in(note).map_or_else(
                    || "写进本机记忆册啦。想忘掉时，去小屋的记忆页找我。".to_owned(),
                    |name| format!("好，{name}。下次见面也这么叫你。"),
                ),
                action: Some(Wave),
                changed: true,
            },
            Err(m) => Answer::say(m, None),
        };
    }
    if has(&["忘记", "忘掉", "删除", "清空"]) {
        return Answer::say(
            "为了避免误删，请到「记忆」选择要忘掉的那一条。应用学习可以在「预测」里单独清空。",
            None,
        );
    }
    if has(&[
        "我叫什么",
        "我的名字是什么",
        "我的昵称",
        "我叫啥",
        "怎么称呼我",
        "还记得我吗",
    ]) && let Some(name) = j.notes.nickname()
    {
        return Answer::say(format!("{name}呀。你让我这么叫你的。"), Some(Wave));
    }
    if asks_memory
        || has(&[
            "记得",
            "还记",
            "记忆",
            "我喜欢什么",
            "我叫什么",
            "我最喜欢什么",
            "我的名字是什么",
            "我叫啥",
        ])
    {
        let query = [
            "你还记得",
            "还记得",
            "你记得",
            "记得",
            "我的",
            "最",
            "什么",
            "吗",
            "？",
            "?",
        ]
        .iter()
        .fold(trimmed.to_owned(), |s, w| s.replace(w, ""));
        let general = asks_memory || has(&["记忆", "记得我吗"]) || query.is_empty();
        let text = match j.notes.recall(if general { "" } else { &query }) {
            Some(n) => format!("记忆册里写着「{n}」。"),
            None if !j.notes.items().is_empty() => {
                "记忆册里还没有找到这件事。想让我记下来，可以说「记住」再加上想保存的话。".into()
            }
            None => "记忆册还是空的。你可以对我说「记住 我喜欢在下雨天读书」。".into(),
        };
        return Answer::say(text, Some(Study));
    }
    if has(&["来信", "读信", "读封信", "你的信", "你写的信", "念封信"]) {
        let index = crate::letters::latest(j.life.awake_seconds);
        let letter = &crate::letters::LETTERS[index];
        return Answer::say(
            format!(
                "《{}》{} 在「星图」的「时光来信」里，还有我画的小画。",
                letter.title,
                letter.message.replace('\n', "")
            ),
            Some(Study),
        );
    }
    if has(&["星图", "你的发现", "你的回忆", "小狐狸的故事"]) {
        let a = &j.life.atlas;
        let entry = &crate::atlas::CHAPTERS[a.latest(j.life.light)];
        return Answer::say(
            format!(
                "我的星图里亮了 {} 颗星。最近一页叫「{}」。{}",
                a.total(j.life.light),
                entry.title,
                entry.story
            ),
            Some(Study),
        );
    }
    if has(&["你在做", "干嘛", "你在干", "状态", "心情", "精力"]) {
        return Answer::say(
            format!(
                "我在{}，{}。精力还剩 {:.0}%，尾巴里攒了 {} 点光。",
                act.label(),
                j.life.mood(act),
                j.life.energy * 100.,
                j.life.light
            ),
            None,
        );
    }
    if has(&["先睡", "晚安", "睡吧", "睡觉", "去休息"]) {
        return Answer::say("晚安。我的小灯留一丁点亮，轻点我就会醒。", Some(Sleep));
    }
    if has(&["起床", "醒醒", "醒来"]) {
        return Answer::say("耳朵先醒了。等我把爪爪也伸开。", Some(Stretch));
    }
    if has(&["饼干", "零食", "吃点", "吃饭"]) {
        return Answer::say("我来接住！这块饼干的边角刚好像星星。", Some(Snack));
    }
    if has(&["散步", "走两步", "走一走", "走走", "去玩吧"]) {
        return Answer::say("这就去巡一圈，一会儿见。", Some(Walk));
    }
    if has(&["趴下", "趴一会", "趴着", "歇一会"]) {
        return Answer::say("好。这里正好能搁下我的下巴。", Some(Lounge));
    }
    if has(&["跳一下", "跳一跳", "跳起来", "跳下来", "蹦一下"]) {
        return Answer::say("三、二、一，接住这点光。", Some(Crouch));
    }
    if has(&["玩", "萤火", "捉星"]) {
        return Answer::say("刚好有一颗萤火溜出来了。你看左边，我看右边。", Some(Hunt));
    }
    if has(&["抱抱", "摸摸", "想你", "喜欢你", "可爱"]) {
        return Answer::say("再靠近一点吧，尾巴给你留了一块很软的地方。", Some(Pet));
    }
    if has(&["你喜欢什么", "你的爱好", "你最喜欢"]) {
        return Answer::say(
            "我喜欢翻星图、在窗边打个盹，还有你摸我耳朵的时候。",
            Some(Pet),
        );
    }
    if has(&["难过", "不开心", "烦", "累", "压力", "伤心", "孤单", "焦虑"]) {
        return Answer::say(
            [
                "可以先把肩膀放松一点。我在这里，陪你待一会儿。",
                "今天辛苦了。想说就说，不想说也可以，我们一起看小灯。",
                "让这会儿慢一点吧。我把最暖和的尾尖挪过来了。",
            ][serial % 3],
            Some(Lounge),
        );
    }
    if has(&["安静", "忙", "专注", "打扰", "工作"]) {
        return Answer::say(
            "好，我先趴在旁边。想让我一直安静，可以打开「安静陪伴」。",
            Some(Lounge),
        );
    }
    if has(&["我喜欢", "我叫", "我的爱好", "我的名字是", "叫我"]) {
        return Answer::say(
            "听到啦。想让我下次也记得，就在这句话前面加上「记住」。",
            Some(Listen),
        );
    }
    if has(&["名字", "你是谁", "你叫什么", "介绍"])
        || lower.trim_matches(['?', '？', '！', '!']) == "lumi"
    {
        return Answer::say(
            "我是 LUMI，住在任务栏边的小狐狸。尾巴里是我捡回来的夜空。",
            Some(Wave),
        );
    }
    if has(&["故事", "星星", "讲个"]) {
        return Answer::say(
            [
                "有颗星星总赶不上天黑。我把它藏进尾巴，它就有了一小块随时都能亮起来的夜空。",
                "我第一次跳上窗沿时，把月亮吓得躲到了云后面。后来才发现，那是我自己的耳朵。",
                "一颗萤火在我的星图上睡着了。第二天我没舍得翻页，于是那晚的夏天多留了一天。",
            ][serial % 3],
            Some(Study),
        );
    }
    if has(&[
        "开心",
        "好高兴",
        "成功了",
        "搞定了",
        "做完了",
        "好消息",
        "太好了",
    ]) {
        return Answer::say("那我要把两只爪子都举起来，替你庆祝一下！", Some(Pet));
    }
    if has(&[
        "你好",
        "嗨",
        "早安",
        "早呀",
        "早上好",
        "在吗",
        "晚上好",
        "下午好",
        "中午好",
    ]) || trimmed == "早"
        || lower
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|w| matches!(w, "hi" | "hello" | "hey"))
    {
        let greeting = match hour {
            5..=10 => "早呀。刚抖干净耳朵上的露水，今天一起慢慢来。",
            11..=17 => "午后好。我给你留了窗沿最亮的那一小块。",
            _ => "我在呢。小灯亮了，今天过得怎么样？",
        };
        let message = j
            .notes
            .nickname()
            .map_or_else(|| greeting.to_owned(), |name| format!("{name}，{greeting}"));
        return Answer::say(message, Some(Wave));
    }
    if has(&["怎么用", "能做什么", "帮助", "模型", "联网"]) {
        return Answer::say(
            "离线时，我听得懂「抱抱」「跳一下」「讲故事」和「记住…」。想聊更复杂的话题，可以在「模型」里连接本机服务或单独授权云端。",
            None,
        );
    }
    Answer::say(
        [
            "这句我还没听懂。离线时可以叫我讲个故事，或陪你捉萤火。",
            "我歪着耳朵听了两遍。这有点超出我的离线词汇了。要不要先抱抱？",
            "这个问题需要语言模型帮忙。我现在离线，可以先安静陪你一会儿。",
        ][serial % 3],
        Some(Listen),
    )
}

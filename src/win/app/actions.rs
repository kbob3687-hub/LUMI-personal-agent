use super::*;
use lumi::learning::parse_names;
impl App {
    fn input(&self, entry: Entry) -> Zeroizing<String> {
        self.panel
            .as_ref()
            .map(|p| p.value(entry))
            .unwrap_or_default()
    }
    fn clear_entry(&mut self, entry: Entry) {
        if let Some(p) = &self.panel {
            p.clear(entry);
            p.focus_edit();
        }
    }
    fn ask(&mut self, title: &str, text: &str) -> bool {
        let ok = shell::ask(
            if let Some(q) = &self.quick {
                q.hwnd()
            } else if self.panel.is_some() {
                self.windows.panel
            } else {
                self.windows.pet
            },
            title,
            text,
        );
        self.last_frame = Instant::now();
        ok
    }
    fn forget_connection(&mut self) {
        self.speech = None;
        self.collapse();
        self.ui.context.clear();
        self.provider = None;
        self.pending = None;
        self.ui.waiting = false;
        self.ui.mode = Mode::Offline;
        self.ui.draft = Mode::Offline;
        self.ui.connected.clear();
        if let Some(p) = &mut self.panel {
            p.reset_inputs();
        }
    }
    fn connect(&mut self) {
        let result = Provider::new(
            self.ui.draft,
            &self.input(Entry::Endpoint),
            &self.input(Entry::Model),
            self.input(Entry::Key),
        );
        match result {
            Err(e) => self.notify(e, true),
            Ok(provider) => {
                let target = &provider.destination;
                let url = format!(
                    "{}://{}:{}{}",
                    if target.tls { "https" } else { "http" },
                    target.host,
                    target.port,
                    target.path
                );
                if target.tls&&!self.ask("单独授权云端模型",&format!(
                    "仅限本次运行，允许向下面的服务发送手动确认的提问吗？\n\n{url}\n模型  {}\n\n每次发送前仍会确认。只发送模型名、固定角色说明和本次输入，另附你填写的认证密钥。聊天记录、本机记忆和行为统计不会附带。服务方可能保存收到的消息。",provider.model)){
                    return;
                }
                let mode = provider.mode();
                self.ui.mode = mode;
                self.ui.connected = format!("{}\n{}", provider.model, url);
                self.provider = Some(Arc::new(provider));
                self.ui.goto(Page::Chat);
                self.notify("已选择服务，未发送消息。", false);
            }
        }
    }
    pub(super) fn send_chat(&mut self, prompt: &str, nearby: bool) {
        if self.pending.is_some() {
            if nearby {
                self.say("还在等上一条回复。");
            }
            return;
        }
        let text = prompt.trim();
        if text.is_empty() {
            if nearby {
                self.collapse();
                self.speech = None;
                return;
            }
            self.notify("写点什么，再按发送。", true);
            return;
        }
        if self.ui.mode == Mode::Offline {
            let serial = self.ui.messages.len() / 2;
            let answer = chat::offline(
                &mut self.data,
                text,
                self.world.act(),
                self.clock.hour,
                serial,
            );
            self.ui.append("你", text.to_owned(), true);
            if nearby {
                self.collapse();
                self.say(&answer.text);
            }
            self.ui.append("LUMI  ·  离线", answer.text, false);
            if let Some(act) = answer.action {
                self.world.interact(&mut self.data.life, act);
            }
            if answer.changed {
                self.flush(true);
            }
            if !nearby {
                self.clear_entry(Entry::Chat);
            }
            self.dirty = true;
            self.reshow = true;
            return;
        }
        let Some(provider) = self.provider.clone() else {
            self.forget_connection();
            return;
        };
        if provider.mode()==Mode::Cloud && !self.ask("确认发送这一条消息",&format!(
            "将发往\n{}\n\n本次消息\n{text}\n\n只另附固定角色说明、模型名和认证信息。确认发送吗？",self.ui.connected)){
            return;
        }
        let (sender, reply) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let question = Zeroizing::new(text.to_owned());
        let context = self.ui.context.clone();
        let worker = std::thread::Builder::new()
            .name("lumi-chat".into())
            .spawn(move || {
                let result = network::send(&provider, &question, &context, &worker_cancel);
                if !worker_cancel.load(Ordering::Acquire) {
                    let _ = sender.send(result);
                }
            });
        if worker.is_err() {
            if nearby {
                self.say("这次没连上模型，稍后再试。");
            }
            self.notify("模型线程无法启动。", true);
            return;
        }
        if nearby {
            self.collapse();
            self.say("让我想一想…");
        } else {
            self.clear_entry(Entry::Chat);
        }
        self.ui.append("你", text.into(), true);
        self.ui.waiting = true;
        self.pending = Some(Pending {
            reply,
            cancel,
            nearby,
        });
    }
    pub(super) fn received(&mut self, result: Result<String, &'static str>, nearby: bool) {
        self.ui.waiting = false;
        if nearby && self.panel.is_none() && self.drag.is_none() {
            self.say(match &result {
                Ok(text) => text.as_str(),
                Err(error) => error,
            });
        }
        match result {
            Ok(text) => {
                if let Some(provider) = &self.provider
                    && let Some(m) = self.ui.messages.last().filter(|m| m.user)
                {
                    self.ui.context.completed(provider, &m.text, &text);
                }
                self.ui.append(self.ui.mode.name(), text, false);
                if self.world.act() != Act::Sleep {
                    self.world.interact(&mut self.data.life, Act::Wave);
                }
            }
            Err(m) => self.ui.append("连接提示", m.into(), false),
        }
        self.dirty = true;
    }
    fn authorize(&mut self) {
        let editing = self.ui.editing_list;
        let raw = if editing {
            self.input(Entry::Names)
        } else {
            Zeroizing::new(self.data.learning.access().names().join(", "))
        };
        let names = match parse_names(&raw) {
            Ok(n) => n,
            Err(e) => {
                self.notify(e, true);
                return;
            }
        };
        let replaces = self.data.learning.access().configured()
            && self.data.learning.access().names() != names;
        let mut note = format!(
            "允许 LUMI 在本机学习以下应用的切换吗？\n\n{}\n\n只用前台进程名作匹配，名单独立保存在加密设置。按编号累计切换、分时段频率和你主动给的反馈。在小屋或右键菜单给出陪伴偏好时，若刚离开名单内应用，也会按该应用的编号细分统计。名单外应用不记录。不会读取屏幕、键盘内容、剪贴板、标题、浏览记录或文件内容。\n\n授权会保留到你暂停或清空，不会把数据发送给模型。",
            names.join("、")
        );
        if replaces {
            note.push_str("\n\n名单有变化，旧统计和反馈会被清除。");
        }
        if !self.ask("授权本机应用学习", &note) {
            return;
        }
        if let Err(e) = self.data.learning.authorize(&raw) {
            self.notify(e, true);
            return;
        }
        self.last_slot = None;
        self.ui.editing_list = false;
        self.notify("已启用本机学习。", false);
        self.flush(true);
    }
    fn toggle(&mut self, key: Switch) {
        let options = &mut self.data.options;
        match key {
            Switch::Chatter => options.chatter ^= true,
            Switch::Quiet => options.quiet ^= true,
            Switch::Top => {
                options.topmost ^= true;
                self.restack();
            }
            Switch::Perch => options.perch ^= true,
            Switch::Pointer => options.pointer ^= true,
            Switch::Economy => options.economy ^= true,
            Switch::Reduced => options.reduced ^= true,
            Switch::Full => options.hide_fullscreen ^= true,
            Switch::Pass => {
                if !self.windows.tray_ok && !self.ui.pass {
                    self.notify("托盘暂不可用，未开启穿透。", true);
                    return;
                }
                self.ui.pass ^= true;
                self.windows.passthrough(self.ui.pass);
                return;
            }
        }
        self.flush(true);
    }
    pub(super) fn restore(&mut self) {
        self.monitor = desktop::monitor_at([0., 0.]);
        self.env.area = self.monitor.work;
        self.env.scale = self.data.options.scale(self.monitor.dpi);
        self.ui.pass = false;
        self.ui.hidden = false;
        self.windows.passthrough(false);
        self.world.home(self.env);
        self.next_clock = 0.;
    }
    fn erase_all(&mut self) {
        if !self.ask("清空 LUMI 的全部本机数据","清除成长、记忆、应用名单、统计、反馈、对话和设置，同时断开模型。此操作无法撤销，确定清空吗？"){
            return;
        }
        self.forget_connection();
        self.data = Journal::default();
        self.ui = State::default();
        self.last_slot = None;
        self.restack();
        self.world = World::new(self.env, 271);
        self.rig = Animator::new(271);
        self.restore();
        self.avoid_save = true;
        if let Some(vault) = &mut self.vault
            && let Err(e) = vault.clear()
        {
            shell::error(self.windows.panel, e);
            self.notify("磁盘记录未能删除。", true);
            return;
        }
        self.notify("已清空，回到离线。", false);
    }
    pub(super) fn handle(&mut self, op: Op) {
        use Op::*;
        self.ui.focus = None;
        self.ui.hover = None;
        self.ui.notice.clear();
        self.dirty = true;
        match op {
            Quick => self.start_quick(None),
            Side => {
                self.collapse();
                if self.ui.hidden || self.ui.pass {
                    self.restore();
                }
                self.world.sit_at_side(self.env);
                self.avoid_save = false;
                if self.data.options.chatter && !self.data.options.quiet {
                    self.say("这根树枝刚刚好。拖我就能下来。");
                }
            }
            Go(page) => {
                if self.panel.is_none() {
                    self.open(page);
                } else {
                    self.ui.goto(page);
                }
            }
            Log => self.ui.show_log ^= true,
            Metrics => self.ui.metrics ^= true,
            Chapter(i) => self.ui.chapter = Some(i.min(lumi::atlas::CHAPTERS.len() - 1)),
            Letter(index) => {
                self.ui.letter = index.map(|n| n.min(lumi::letters::LETTERS.len() - 1));
            }
            Wear(choice) => {
                if choice.valid(self.data.life.awake_seconds) {
                    self.data.life.pin = choice;
                    self.flush(true);
                }
            }
            Play(act) => {
                self.world.interact(&mut self.data.life, act);
                if self.panel.is_none() && !self.data.options.quiet {
                    let phrase = match act {
                        Act::Snack => Some("星星饼干，给我留一口！"),
                        Act::Hunt => Some("小灯溜出来了。"),
                        Act::Follow => Some("我跟着光标走。"),
                        Act::Sleep => Some("晚安，点点我就醒。"),
                        _ => None,
                    };
                    if let Some(text) = phrase {
                        self.say(text);
                    }
                }
                self.avoid_save = false;
                if self.ui.page == Page::Atlas && self.world.act() == act {
                    self.notify(format!("LUMI 正在{}。", act.label()), false);
                }
            }
            Toggle(k) => self.toggle(k),
            Size(i) => {
                self.data.options.size = i.min(3);
                self.flush(true);
            }
            More(welcome) => {
                if self.data.learning.access().active() {
                    self.data.learning.feedback(self.clock.band(), welcome);
                    if self.world.act() != Act::Sleep && (!welcome || !self.data.options.quiet) {
                        self.world.interact(
                            &mut self.data.life,
                            if welcome { Act::Wave } else { Act::Lounge },
                        );
                    }
                    let result = if welcome {
                        "这个时段我会更主动。"
                    } else {
                        "这个时段我会安静些。"
                    };
                    if self.panel.is_some() {
                        self.notify(result, false);
                    } else {
                        self.say(result);
                    }
                    self.flush(true);
                }
            }
            SaveNote => {
                let note = self.input(Entry::Note);
                match self.data.notes.remember(&note) {
                    Ok(()) => {
                        self.ui.note_page = 0;
                        self.clear_entry(Entry::Note);
                        self.notify("已写入本机记忆册。", false);
                        self.flush(true);
                    }
                    Err(e) => self.notify(e, true),
                }
            }
            Erase(i) => {
                if let Some(item) = self.data.notes.items().get(i) {
                    let msg = format!(
                        "确定忘记下面这句话吗？\n\n{item}\n\n为清除聊天里可能出现的副本，也会清空当前对话并停止等待回复。已发送的消息无法撤回。"
                    );
                    if self.ask("忘记一条记忆", &msg) {
                        self.data.notes.forget(i);
                        self.ui.note_page = self
                            .ui
                            .note_page
                            .min(self.data.notes.items().len().saturating_sub(1) / 3);
                        self.ui.reset_chat();
                        self.pending = None;
                        self.flush(true);
                        self.notify("已忘记，并清除当前对话。", false);
                    }
                }
            }
            ClearNotes => {
                if self.ask(
                    "清空记忆册",
                    "清除全部手写记忆和当前聊天记录？应用统计与成长会保留。",
                ) {
                    self.data.notes.clear();
                    self.ui.note_page = 0;
                    self.ui.reset_chat();
                    self.pending = None;
                    self.flush(true);
                    self.notify("记忆册已清空。", false);
                }
            }
            NotePage(d) => {
                self.ui.note_page = self
                    .ui
                    .note_page
                    .saturating_add_signed(d as isize)
                    .min(self.data.notes.items().len().saturating_sub(1) / 3)
            }
            EditList => self.ui.editing_list = true,
            CancelList => self.ui.editing_list = false,
            Authorize => self.authorize(),
            Pause => {
                self.data.learning.pause();
                self.last_slot = None;
                self.ui.editing_list = false;
                self.flush(true);
                self.notify("已暂停，不再查询应用名。", false);
            }
            Forget => {
                if self.ask(
                    "清空学习记录",
                    "清空白名单、预测统计和陪伴偏好，并撤销学习授权？",
                ) {
                    self.data.learning.forget();
                    self.last_slot = None;
                    self.flush(true);
                    self.notify("学习授权和记录已清空。", false);
                }
            }
            Vote(liked) => {
                if self.data.learning.vote(liked) {
                    self.notify("已反馈，不改变这次成绩。", false);
                    self.flush(true);
                }
            }
            Mode(mode) => {
                self.ui.draft = mode;
                if let Some(p) = &mut self.panel {
                    p.reset_inputs();
                }
            }
            Connect => self.connect(),
            Disconnect => {
                self.forget_connection();
                self.notify("已断开，回到离线。", false);
            }
            Chat => {
                let text = self.input(Entry::Chat);
                self.send_chat(&text, false);
            }
            Prompt(text) => self.send_chat(text, false),
            LocalTurns => {
                if self.ui.mode != chat::Mode::Local || self.pending.is_some() {
                    return;
                }
                if self.ui.context.enabled(){
                    self.ui.context.clear();
                    self.notify("已停止附带上文。",false);
                } else if self.ask("允许本机模型使用上文", &format!(
                    "仅用于当前本机服务\n{}\n\n从开启后开始，手动发送消息时会附上该服务最近完成的最多 3 轮问答。不会追溯已有对话，不附带记忆、应用或桌面信息。\n\n本机服务也可能自行联网，确认你信任它。断开、清空或退出后自动关闭。是否开启？", self.ui.connected))
                    && let Some(provider)=&self.provider && self.ui.context.enable(provider) {
                    self.notify("从下一轮开始连续对话。",false);
                }
            }
            Scroll(d) => {
                self.ui.scroll = self
                    .ui
                    .scroll
                    .saturating_add_signed(d as isize)
                    .min(self.ui.line_count().saturating_sub(14))
            }
            ClearChat => {
                if self.ui.messages.is_empty()
                    || self.ask(
                        "清空当前对话",
                        "清空本次聊天并取消等待中的回复？你明确保存的记忆仍会保留。",
                    )
                {
                    self.pending = None;
                    self.speech = None;
                    self.ui.reset_chat();
                    self.clear_entry(Entry::Chat);
                }
            }
            Cancel => {
                self.pending = None;
                self.ui.waiting = false;
                self.notify("已取消等待，已发送的消息无法撤回。", false);
            }
            Home => self.restore(),
            Hide => {
                if self.windows.tray_ok || self.ui.hidden {
                    self.ui.hidden ^= true;
                    self.data.learning.disconnect();
                    self.last_slot = None;
                } else {
                    self.notify("托盘暂不可用，未隐藏。", true);
                }
            }
            Quit => self.quit = true,
            Reset => self.erase_all(),
        }
        self.reshow = true;
        self.next_env = 0.;
        let _ = self.schedule(16);
    }
}

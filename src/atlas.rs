//! Persistent memories of LUMI's own little adventures. This is deliberately
//! independent of the user's notes and the consent-gated application model.
//! Six bounded counters and a discovery index, no event log or clock.
use crate::motion::Act;
use serde::{Deserialize, Serialize};

pub struct Chapter {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub hint: &'static str,
    pub story: &'static str,
    pub goal: u32,
    pub portrait: Act,
    pub invitation: &'static str,
    pub activity: Act,
}

pub const CHAPTERS: [Chapter; 8] = [
    Chapter {
        title: "初遇",
        subtitle: "耳朵尖的第一束光",
        hint: "第一次见到你",
        story: "我从一条很长的彗尾上滑下来，落在桌面最暖的角落。你没来得及问我的名字，头顶的小灯就先亮了。那是我说的第一声你好。",
        goal: 1,
        portrait: Act::Wave,
        invitation: "打个招呼",
        activity: Act::Wave,
    },
    Chapter {
        title: "小雨",
        subtitle: "胡须上的露珠",
        hint: "洗完一次脸",
        story: "洗脸的时候，一滴水顺着胡须滚到了鼻尖。我没敢动，仔细看了看，里面居然住着一只更小的我。它也正努力忍着不打喷嚏。",
        goal: 1,
        portrait: Act::Wash,
        invitation: "洗洗脸",
        activity: Act::Wash,
    },
    Chapter {
        title: "纸舟",
        subtitle: "沿着书脊航行",
        hint: "静静读一会儿星图",
        goal: 3,
        story: "书页的中缝刚好够一条小船通过。我把读完的那一页折成船，吹一口气，让它把昨晚做的梦送到下一页。",
        portrait: Act::Study,
        invitation: "一起翻星图",
        activity: Act::Study,
    },
    Chapter {
        title: "流萤",
        subtitle: "光点也怕黑",
        hint: "把萤火送回尾巴",
        goal: 3,
        story: "第三次捉到它时，我才知道它为什么总往外跑。尾巴里太黑了。现在我每天留一小块月光在那儿，给它照回家的路。",
        portrait: Act::Hunt,
        invitation: "追一颗萤火",
        activity: Act::Hunt,
    },
    Chapter {
        title: "风筝",
        subtitle: "脚底下的一阵风",
        hint: "腾空后稳稳落地",
        goal: 5,
        story: "有那么一瞬间，四只爪子都离开了地面。我想我大概会飞。后来每次落地，我都先摇摇尾巴，假装是我想下来了。",
        portrait: Act::Air,
        invitation: "跳一下",
        activity: Act::Crouch,
    },
    Chapter {
        title: "弯月",
        subtitle: "一只绒毛做的摇篮",
        hint: "安睡至少 40 秒",
        goal: 5,
        story: "月亮借我的尾巴打了个盹。睡醒后，它留下一道浅浅的弧线。我照着那道弧线把自己团起来，果然很快就睡着了。",
        portrait: Act::Sleep,
        invitation: "睡一会儿",
        activity: Act::Sleep,
    },
    Chapter {
        title: "足迹",
        subtitle: "窗沿尽头的远方",
        hint: "自己散一会儿步",
        goal: 40,
        story: "从这头走到那头，窗沿比我想的长多了。每隔几步我就留下一点星屑。回头一看，原来我也能画出一条小小的银河。",
        portrait: Act::Walk,
        invitation: "沿边走走",
        activity: Act::Walk,
    },
    Chapter {
        title: "守灯",
        subtitle: "留给你的那盏灯",
        hint: "慢慢收集星光",
        goal: 200,
        story: "我把最暖的一点光装进了铃铛。你忙的时候，我走路会很轻很轻。等你回过头来的时候，灯还在这里亮着。",
        portrait: Act::Pet,
        invitation: "摸摸头",
        activity: Act::Pet,
    },
];

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Atlas {
    counts: [u32; 6],
    latest: u8,
}
impl Atlas {
    pub fn progress(&self, index: usize, light: u32) -> u32 {
        match index {
            0 => 1,
            1..=6 => self.counts[index - 1],
            7 => light,
            _ => 0,
        }
    }
    pub fn discovered(&self, i: usize, light: u32) -> bool {
        CHAPTERS
            .get(i)
            .is_some_and(|entry| self.progress(i, light) >= entry.goal)
    }
    pub fn total(&self, light: u32) -> usize {
        (0..CHAPTERS.len())
            .filter(|&i| self.discovered(i, light))
            .count()
    }
    pub fn latest(&self, light: u32) -> usize {
        let id = self.latest as usize;
        if self.discovered(id, light) { id } else { 0 }
    }
    pub(crate) fn lit(&mut self, light: u32) {
        if light == CHAPTERS[7].goal {
            self.latest = 7;
        }
    }
    pub(crate) fn milestone(&mut self, act: Act, age: f32) -> bool {
        use Act::*;
        let (i, when) = match act {
            Wash => (1, 2.05),
            Study => (2, 4.7),
            Hunt => (3, crate::ritual::RETURN),
            Land => (4, 0.28),
            Sleep => (5, 40.),
            Walk => (6, 1.5),
            _ => return false,
        };
        if age < when {
            return false;
        }
        let k = &mut self.counts[i - 1];
        *k = k.saturating_add(1);
        if *k == CHAPTERS[i].goal {
            self.latest = i as u8;
        }
        true
    }
}

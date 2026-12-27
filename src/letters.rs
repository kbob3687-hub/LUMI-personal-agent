//! Letters are authored fiction. Their only input is LUMI's cumulative
//! running time. There is no delivery log, real date, reminder or network.
use crate::motion::Act;
use serde::{Deserialize, Serialize};

pub struct Letter {
    pub hours: u32,
    pub title: &'static str,
    pub pin: &'static str,
    pub message: &'static str,
    pub pose: Act,
}

// Keep indices stable across releases. The four short lines are laid out
// like lines of a handwritten letter at the notebook's smallest scale.
pub const LETTERS: [Letter; 12] = [
    Letter {
        hours: 0,
        title: "写给屏幕那一边",
        pin: "小信封",
        message: "我在桌角找到了一个寄信的地方。\n信封太小，装不下整条尾巴，\n我只好拔下一根最软的绒毛。\n拆信时轻一点，它有点怕痒。",
        pose: Act::Wave,
    },
    Letter {
        hours: 2,
        title: "一粒绿豆的远行",
        pin: "新芽",
        message: "口袋里的绿豆不见了。\n找了半天，它正从围巾里探头。\n我带它绕着窗台走了一圈，\n现在它比我还认识路。",
        pose: Act::Listen,
    },
    Letter {
        hours: 8,
        title: "雨天的小把戏",
        pin: "雨滴",
        message: "两滴雨沿着玻璃往下跑。\n我赌左边那滴先到，\n它们却在半路抱成了一团。\n这下，我得请两滴雨吃饼干了。",
        pose: Act::Wash,
    },
    Letter {
        hours: 24,
        title: "纸船的乘客",
        pin: "纸舟",
        message: "我折了一条能坐两个人的船。\n你的位置让给了一朵云，\n我的位置让给了水里的倒影。\n我们就在岸边，陪它们走一段吧。",
        pose: Act::Study,
    },
    Letter {
        hours: 48,
        title: "春风漏了一针",
        pin: "海棠",
        message: "花瓣把小路缝成了粉色。\n风走得太急，漏掉了一小截。\n我把爪子轻轻按在缺口上，\n开出了一朵有四片花瓣的小脚印。",
        pose: Act::Pet,
    },
    Letter {
        hours: 96,
        title: "灯下的暗号",
        pin: "萤火",
        message: "那只萤火虫又来找我了。\n它亮两下，我就眨两下眼睛。\n刚才它一口气亮了七下，\n我眨到一半，居然睡着了。",
        pose: Act::Hunt,
    },
    Letter {
        hours: 168,
        title: "一小勺海",
        pin: "贝壳",
        message: "我把耳朵贴在贝壳上。\n先听见海，然后是风，\n再后来，听见一只小狐狸说，\n请把耳朵挪开，我也想听。",
        pose: Act::Lounge,
    },
    Letter {
        hours: 288,
        title: "借一根羽毛",
        pin: "羽毛",
        message: "鸟儿借给我一根羽毛做笔。\n我用它在风里写了一个早安。\n字迹从山顶飞走的时候，\n好几片云都跟着抬起了头。",
        pose: Act::Stretch,
    },
    Letter {
        hours: 480,
        title: "秋天的书签",
        pin: "枫叶",
        message: "一片叶子落进了我最爱的书。\n今天再翻到那一页，\n故事还停在那句话，\n叶子却悄悄把秋天读完了。",
        pose: Act::Study,
    },
    Letter {
        hours: 768,
        title: "月亮值夜班",
        pin: "弯月",
        message: "月亮来敲门，问我困不困。\n我把铃铛解下来挂在它的尖角上。\n今晚换它坐在窗边，\n我负责在梦里给它留一盏灯。",
        pose: Act::Sleep,
    },
    Letter {
        hours: 1440,
        title: "两串脚印",
        pin: "雪花",
        message: "下雪了，我出门走了一小段。\n回来时故意绕开自己的脚印。\n站在门口回头看，像有两个朋友\n肩挨着肩，一起走到了这里。",
        pose: Act::Walk,
    },
    Letter {
        hours: 2880,
        title: "给你留的钥匙",
        pin: "星钥",
        message: "还记得第一封信里的绒毛吗？\n它已经长成了一条小小的银河。\n我在河边盖了间有两扇窗的屋子。\n一扇看星星，一扇等你回来。",
        pose: Act::Wave,
    },
];

pub fn latest(seconds: f64) -> usize {
    LETTERS
        .partition_point(|l| seconds >= f64::from(l.hours) * 3600.)
        .saturating_sub(1)
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Pin {
    #[default]
    Auto,
    Plain,
    Keep(u8),
}
impl Pin {
    pub fn valid(self, seconds: f64) -> bool {
        !matches!(self, Self::Keep(n) if usize::from(n) > latest(seconds))
    }
    pub fn visible(self, seconds: f64) -> Option<u8> {
        let index = latest(seconds) as u8;
        match self {
            Self::Keep(n) if n <= index => Some(n),
            Self::Auto if index != 0 => Some(index),
            _ => None,
        }
    }
}

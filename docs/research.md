# 设计调研与取舍

LUMI 的设计问题是怎样让一只小狐狸自己过日子，等你有空时又能接住你的注意力。下面记录了影响实现的项目、论文、系统接口和可检验的取舍。项目代码、角色模型、贴图、声音和训练数据均未从这些参考项目移植。

## 桌面与角色

| 资料 | 值得借鉴的做法 | 在 LUMI 中的处理 |
| --- | --- | --- |
| [AIRI 项目与分层架构](https://github.com/moeru-ai/airi) 和 [VRM 渲染生命周期复盘](https://airi.moeru.ai/docs/en/blog/DevLog-2026.03.14/) | 将舞台、角色渲染和模型服务解耦。反复加载角色时，资源所有权和销毁时机直接影响开销。 | 只有一个桌面角色渲染器。窗口、DIB、图层随所有者销毁，DPI 改变后重建当前一套缓存。模型服务不会持有窗口或驱动生命循环。 |
| [VPet 的 FoodAnimation 和美术许可说明](https://github.com/LorisYounger/VPet) | 让道具夹在前后角色图层之间，互动才会有真实接触。动画素材有独立的使用约束。 | 自绘曲线和骨骼。躯干、后爪、头部、饼干或书、前爪、光效依次绘制。饼干会被吃掉，书页会越过书脊，光点与手腕共享接触时刻。 |
| [eSheep / desktopPet](https://github.com/Adrianotiger/desktopPet) | 任务栏、窗沿、跨显示器和跌落让真实桌面成为活动空间。 | 以每个显示器的工作区为地面。只用前台窗口外框，按足底穿越窗沿的时刻碰撞。拖动换屏，窗口消失后自然落下。 |
| [Windows 分层窗口](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features) 和 [UpdateLayeredWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-updatelayeredwindow) | 逐像素透明、无激活窗口、局部尺寸决定绘制开销。 | 单个小型 BGRA 表面，默认只在角色可见像素上接收点击。可整窗穿透。状态页走单独的按需窗口，关掉小屋会释放其绘图资源。 |

起初比较了浏览器舞台、3D 引擎、Live2D 以及原生分层窗口。此项目只需要一个角色、平面窗沿和一套控制面板。原生路径能把常驻开销控制在一套小尺寸曲线图层和一个事件循环内，也让用户不需要运行额外的模型服务、游戏引擎或网页进程。代价是需要自行处理中文输入、控件焦点、任务栏重启、DPI 和合成。见 [实现说明](architecture.md)。

## 主动性与长期记忆

| 资料 | 设计判断 |
| --- | --- |
| [Proactive Agent 论文](https://arxiv.org/abs/2410.12361) 与 [项目代码](https://github.com/thunlp/ProactiveAgent) | 将是否打扰用户当作一个单独的问题。LUMI 的主动行为仅限自己的表情、动作与靠近。安静开关优先。授权后可结合时段、专注持续时间和显式正负反馈调节。没有后台大模型、系统操作、弹窗提醒或自动发消息。 |
| [Generative Agents](https://arxiv.org/abs/2304.03442) | 连续的小计划、可检索的过去及下一步意图能增加行为的连贯性。LUMI 用可中断的短计划串联动作，例如侧耳、捉光、翻星图。星图以完成的小事解锁故事，不保存用户生活流水。 |
| [Mem0](https://github.com/mem0ai/mem0) 与 [Letta 的记忆管理](https://github.com/letta-ai/letta-docs-md/blob/main/configuration/memory/index.md) | 借鉴写入与召回分离、可直接检查的记忆。个人记忆只有明确写下的短句，允许逐条删除。用文字片段重合度排序，避免后台提取、向量服务、全量对话和自动推断敏感事实。星图、手写记忆、应用统计和模型短上下文各有独立边界。 |

## 下一次应用切换

[APPM 的工作](https://www.dfki.de/en/web/research/projects-and-publications/publication/7073)探讨怎样在缺少附加传感器的情况下从序列适应习惯。[DeepAPP](https://sites.ucmerced.edu/files/wdu/files/2019sensys-deepapp.pdf)讨论了马尔可夫和上下文模型难以覆盖复杂习惯的局限。这两份工作面向移动设备。Windows 多窗口的焦点切换、持续时间与应用启动的含义不同，文献数值不能移作本机成绩。

LUMI 预测的是下一个稳定停留、且不同于刚才应用的白名单编号。采用总频率、近期频率、粗时段、一阶和二阶转移的在线混合。依据 [River 逐次验证](https://riverml.xyz/latest/api/evaluate/progressive-val-score/)的思路，先固定分布，再用真实下一步评分，最后学习。手动反馈只改变之后的分布。名单外事件直接断开序列。永远不会预加载、启动或切换应用。

刻意保留一个反例。均匀随机切换时，五个候选的期望命中率只有 20%。[合成实验](verification.md)中规则序列、反转习惯与随机噪声共用完全相同的计分代码。实际使用要看个人样本数、近况和同一批样本上的频率基线。

## 系统接口与授权边界

- 只有用户授权后才会通过 [QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew) 在内存里匹配进程文件名。匹配失败不会记录原名、路径或编号。白名单与记录存在同一个用户的加密存档中，编号属于可映射的假名，不能理解为数学意义的不可重识别。
- [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) 用当前 Windows 用户保护存档。[CreateMutexW](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createmutexw) 用于同一会话的单实例控制。[GetDriveTypeW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdrivetypew) 用于拒绝将本机存档直接放在映射网络盘。详细边界见 [隐私说明](privacy.md)。
- 对话采用 [Chat Completions](https://developers.openai.com/api/reference/resources/chat) 的文本子集，可使用 [Ollama 兼容服务](https://docs.ollama.com/openai)。[WinHTTP 选项](https://learn.microsoft.com/en-us/windows/win32/winhttp/option-flags) 和 [WinHttpOpen](https://learn.microsoft.com/en-us/windows/win32/api/winhttp/nf-winhttp-winhttpopen) 用来禁用重定向、环境认证、Cookie 与代理自动发现。服务端由用户选择。
- [PE 资源目录规范](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)、[应用清单](https://learn.microsoft.com/en-us/windows/win32/sbscs/application-manifests)、[样式启用](https://learn.microsoft.com/en-us/windows/win32/controls/cookbook-overview)和 [Edit 提示文本](https://learn.microsoft.com/en-us/windows/win32/controls/em-setcuebanner)支持在同一个 EXE 里交付图标、版本和原生输入提示。正常启动使用当前用户权限。


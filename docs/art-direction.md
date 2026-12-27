# 尾巴里的一小片夜空

LUMI 是一只守着微光的幼狐。白天它试着把浮光拍进尾巴，入夜就蜷着尾巴看灯。它的注意力先被眼睛和耳朵暴露，随后才轮到头和身体。没有照顾惩罚，也不会因离开而生病。

## 从原画到运动

[角色原画](../assets/lumi-key.png) 确立比例和光色。桌面角色采用独立的曲线绘制，身体重心、支撑脚和视线分开求解。脸颊、耳内绒毛、额发、尾焰都用不对称轮廓。星灯随加速度偏转，眨眼需要闭合、停留、睁开三个阶段。脚掌接地，落地时先屈身再回弹。趴下时头放到前爪上，耳朵向外张，尾巴拢近。减少动作时保留呼吸、眼神和用户主动触发的反应。

## 窗口设计

原本考虑同宽数值卡片。那会让人进门先看见一排仪表，难以认出这是谁的家。把首页改成一张横向的傍晚插画，星灯是画面最亮处。日常动作放在文字下方，实验指标移到独立的预测页。

| 名称 | 色值 | 用途 |
| --- | --- | --- |
| 墨蓝 | #222341 | 身份、标题、深色背景 |
| 晚霞 | #5955A6 | 当前项、主操作、远山 |
| 薄荷 | #19776E | 离线状态和确认反馈 |
| 萤火 | #FFCF72 | 暗处的灯和星星 |
| 霜色 | #F7F8FD | 阅读底色 |
| 石青 | #5D617E | 次要文字 |

中文选用系统 Microsoft YaHei UI 和粗体，英文与数字用 Segoe UI。标题、说明和操作按左边线排列，只有图标和按钮短词居中。按桌面可用高度与 DPI 适配，避免横向滚动。

```
┌────────┬──────────────────────────┐
│ LUMI   │   天色  ·  问候    星灯    │
│        │   即时心情         小狐狸  │
│ 陪伴   │   互动             远山    │
│ 对话   ├──────────────────────────┤
│ 记忆   │   身体状态       它在想什么 │
│ 预测   │   能量、好奇      动作理由   │
│ 设置   │   成长           最近决定   │
└────────┴──────────────────────────┘
```

## 十二封时光来信

信纸的折痕、邮票齿孔、爪印和红蓝封边都用矢量笔触绘制。[来信页](media/letter.png)左半张采用 246 × 308 的画幅。场景由晨昏配色、远山、近景和同一套角色动作组合，首尾两幅里的屋子互相呼应。最后一封里，第一封寄出的绒毛长成了银河。

[全套插画与领针](media/letters.png)由 `examples/postcards.rs` 生成。水滴、纸船、萤火、星钥等图案同时用于邮票和围巾，戴上后跟随围巾节点摆动。睡觉和趴下时下巴趴在围巾上，领针和铃铛会一起被遮住。

## 原画生成记录

使用内置 image_gen 生成了透明角色原画。运行时关节与曲线由项目源码定义。生成时使用的完整提示如下。

```text
Use case: stylized-concept
Asset type: Original character key art and icon for LUMI, a tiny dusk-light forest spirit that lives on a desktop. Single professional, exquisite Japanese picture-book game mascot illustration, isolated clean cutout, TRANSPARENT background with actual alpha.
Subject: One extremely endearing fluffy baby comet fox, a petite rounded sitting pear body under an oversized soft rounded ivory head. Two tall triangular velvety midnight-indigo fox ears with rounded tips, warm coral-pink inner ears and fluffy tufts of vanilla fluff. Three tiny fluffy cream bangs between the ears. A single curved fine amber antenna ending in a small luminous honey-yellow four-pointed star like a firefly between the ears, attached to its crown. Large glossy deep blue oval eyes with turquoise lower rims, bright white catch lights, two blush apricot cheek smudges, a tiny cocoa button nose and tiny w-shaped smile. Short soft front paws, little hind beans. A turquoise to jade short neckerchief with a single little round gold bell. ONE spectacular big fluffy curved comet tail curling up on the viewer's RIGHT behind the body. The tail is midnight indigo fading through periwinkle to a creamy white wisp at the tip, with tiny golden stars sprinkled IN the fur.
Composition: Full body sitting facing us, looking straight at us, both eyes completely visible, head very slightly tilted in gentle curious attention. Keep entire animal and tail in frame, centered like a sticker but no sticker border. Fills most of a square canvas. One character only.
Style: Impeccable premium 2D character illustration with painterly soft cel shading, charming rounded organic shapes, clean tapered warm dark muted aubergine ink contour, subtle warm rim light, opalescent highlights, delicate color transitions, stunningly cute, legible silhouette even at small sizes. Avoid 3D render, realism, fuzz noise, photorealism, chibi human, busy embellishments, extra props, floating decorations, ground, background, shadow, watermark, white outline, letters or text.
```


# 参与开发

从 [README](README.md) 构建 Windows x64 版本。先看[模块边界](docs/architecture.md)，涉及桌面输入、保存或联网时同时阅读[隐私说明](docs/privacy.md)。分支按用途命名为 `fix/简短描述`、`feat/简短描述` 或 `docs/简短描述`。

## 一次改动

1. 描述能复现的场景和预期结果。用测试或可重复的渲染帧说明改动。
2. 保持核心逻辑可单独运行。计时、工作区、指针和授权由平台层提供。新 Windows 句柄应明确所有者、失败路径和释放时机。用 `SAFETY` 说明不安全块中的有效期及不变量。
3. 运行 `.\scripts\check.ps1`。检查会执行格式、Clippy、全部测试、文档测试、合成预测实验和发布编译。已有缓存可加 `-Offline`。
4. 影响窗口、DPI 或输入时加 `-Native`。改美术时加 `-Studio`，在浅色和深色背景查看透明边缘、脚底、接触点、眨眼与关键帧过渡。请提交由程序自身绘图缓冲区导出的图，不含个人桌面。
5. 说明验证的 Windows 构建、缩放比例和未能验证的情况。不要带上 `target`、`.tools`、`.qa`、`dist`、凭据或任何真实存档。

### 角色

优先调整 `src/motion.rs` 与 `src/ritual.rs` 中的姿态和接触时间，再调整 `src/art` 的轮廓和层次。静止姿势也要保留细微呼吸。动作完成时才触发星图里程，重复绘制同一帧不能重复计数。图标由 `cargo run --locked --release --example icon` 输出。涉及角色和素材的改动请说明来源与许可。

### 数据和模型

- 默认离线。未授权、暂停、隐藏或清除后，学习路径上的进程匹配闭包不得被调用。测试只用虚构文件名和合成序列。
- 序列先预测再评分再更新。报告样本数、常用基线和无规律对照。手动评价不得追改既往分数。
- 改动存档格式时考虑旧版、损坏和未知版本。添加加密往返、失败不覆盖和明确清空的回归测试。
- 云端授权与应用学习互相独立。用回环假服务核对实际请求体和重定向处理，不使用个人账号。避免在诊断信息中写入原始请求、响应或完整路径。

## 出包前

在有交互桌面的环境运行以下命令。冒烟测试需要 PowerShell 7.4+，并要求先从托盘退出其他正常运行的 LUMI。它使用独立的临时用户数据目录。不要对正在使用的个人存档做自动操作。

```powershell
.\scripts\check.ps1 -Native -Studio
.\scripts\package.ps1 -Offline -IncludeDependencies
python .\scripts\verify-release.py
.\scripts\rebuild.ps1 -RequireIdentical
.\scripts\smoke.ps1 -Executable (Resolve-Path .\LUMI.exe).Path
```

打包脚本使用明确文件清单，新增源码目录或文件类型时一并检查收录规则。变更依赖后复核锁文件、运行时依赖和第三方许可。更换编译工具链时也要核对所附 Rust 库许可。压缩包和清单保持同批生成。

可选的 `-IncludeDependencies` 使用 Python 3.11+ 和 `cargo vendor`。在没有合并过离线包的源码树中执行，如缺少其他目标平台的依赖，可先运行 `cargo fetch --locked`。只制作便携包和项目源码时省略该参数。运行 `python scripts/bundle-deps.py --verify` 可单独核验依赖压缩包中的包版本和文件哈希。

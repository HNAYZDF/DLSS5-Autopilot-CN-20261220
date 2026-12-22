# DLSS 5 Autopilot

[English](README.md)

为从未自带 DLSS 5 的游戏加入 DLSS 5 神经渲染。它会找到你的游戏，逐个读取，为每个游戏挑选适合游戏和显卡的路线，并在运行时从各组件自己的发布方下载全部所需部件。游玩结束后，**生效了吗？** 会读取游戏日志，说明发生了什么、是哪一部分停住了；**卸载** 会移除写入的每一个文件，并还原被替换的文件。单个 `.exe`，无需安装，无需管理员权限。

**[下载最新版本](../../releases/latest)** · Windows 10/11 · NVIDIA RTX 20 或更新型号，Radeon RX 9000（RX 7000 为实验性） · 支持英语、简体中文、俄语、西班牙语和葡萄牙语（巴西）

DLSS5-Autopilot 只在本仓库的 [Releases 页面](../../releases) 发布。名称相似的其他仓库——如 "DLSS5 injector"、"DLSS5 for GTA 5"、"DLSS 5 swapper" 之类——都不是本项目。

**[共享结果，每款游戏一页](https://kizzuwatnaa.github.io/DLSS5-Autopilot/games/)** · **[日志诊断](https://kizzuwatnaa.github.io/DLSS5-Autopilot/doctor/)**：粘贴一份 DLSS 5 日志，看看哪里出了问题

<p align="center"><img src="docs/screenshots/library.png" alt="游戏库：每个游戏都有自己的封面，并用一行文字标明 DLSS 5 是已安装、需要更新，还是带有反作弊" width="900"></p>

## 功能

### 1. 自动尝试路线，直到游戏画出画面

在游戏页面点 **autopilot**：它会安装一条路线，启动游戏，读取运行中的游戏加载了哪些 DLL，并询问游戏内探针是否画出了帧——在 feeder 路线上还会检查 DLSS 5 馈送是否运行。加载了却没有画出任何画面的路线不算成功；autopilot 会说明自己看到了什么，然后换下一条路线。尝试顺序取决于游戏、你的显卡，以及其他人的结果在你当前驱动上的表现（实验性）。如果答案是没生效，或安装中途停住，**让 autopilot 尝试其余路线** 会对这款游戏还没试过的路线再跑一轮。

探针是每条 ReShade 路线都会安装的 ReShade 插件。在游戏中，ReShade 的覆盖层里会有一个 **DLSS 5 Autopilot** 标签页：已呈现帧数、feeder 路线上馈送是否运行、帧时间、效果开销、已用显存与游戏预算的对比，以及 **有效** / **无效**、**开关对比截图**、**录制 20 秒片段** 和 **基准测试 60 秒**。

### 2. 说明出了什么问题，问题出在哪一方

玩完游戏并关闭后，答案会自己弹出来，也可以手动点 **生效了吗？**：工具会读取 ReShade 的日志、插件的日志、OptiScaler 的日志、游戏当时加载了哪些模块，以及 Windows 自己的崩溃记录，然后说明模型是否运行过；如果没有运行，是哪一部分停住了（本工具的安装、组件本身、NVIDIA 驱动、游戏，还是电脑上的其他东西），以及下一步该怎么做。如果换一条路线可能改变结论，它会提供 **尝试 _路线_**；工作区域高于 50 % 时崩溃，则会提供 **尝试 50% 工作区域**。诊断逻辑的每一次改动，都会拿 188 份用户提交的 bug 报告日志重新回放验证。

同一套诊断也在浏览器里提供，即 [日志诊断](https://kizzuwatnaa.github.io/DLSS5-Autopilot/doctor/)：把其页面上列出的各组件的日志拖进去（无论当初是哪个工具安装的），就能看到问题出在谁身上、该怎么处理。日志不会离开浏览器。

### 3. 展示其他人验证有效的配置

**分享结果** 会把本次会话加入公开列表；发送前你会先看到一个完整的 GitHub issue 内容：游戏、路线、显卡、驱动、是否生效，以及当时的设置和基准测试（如果有）。安装前，工具里的游戏页面会先读取这个列表：每条路线在这款游戏中成功的频率；如果已试过的路线全都失败，会列出还没人试过的路线；一旦有三条成功结果一致，就会出现 **应用已验证的设置（N / M）**，一键套用那些设置。**设置代码** 会把你的路线和设置复制成一段简短的 `D5-...` 代码，方便发到论坛；**粘贴代码** 可以在别人的电脑上还原这些设置。

这份列表同时也是一个网站：[每款游戏一页](https://kizzuwatnaa.github.io/DLSS5-Autopilot/games/)，包含成功率最高的路线、每条路线与每种驱动的计数、有效设置及其代码，以及按显卡分类的基准测试。游戏页面上的 **共享结果** 会直接打开对应的页面。

### 4. 你的游戏，一键装好

游戏库会列出它找到的每一个游戏——Steam、Epic、GOG、EA、Ubisoft、Battle.net、Rockstar、Amazon、itch、Heroic、Xbox/Game Pass、各类文件夹以及 19 种模拟器——每个游戏都带封面和一行状态：已安装、运行正常、需检查、可更新、反作弊。打开游戏点 **安装**：工具已经读取了可执行文件和游戏文件夹，并从覆盖 DirectX 8 到 12、Vulkan、OpenGL、32 位、模拟器和 RTX Remix 模组的十一条路线中挑好了一条。**设置** 只显示该路线用得到的选项，**卸载** 会还原它替换过的每一个文件。

游戏更新删除或替换了这些文件时，游戏页面会给出提示，点 **恢复我们的文件** 就能用同样的设置重新安装。每次被你标记为“生效”的会话，都会记住当时运行的各个版本——ReShade、OptiScaler、`nvngx_dlssnr.dll`、DLSS、feeder 以及 renodx 插件；更新把游戏弄坏时，**回到之前可用的版本** 会精确重装那一组版本。

<p align="center"><img src="docs/screenshots/game.png" alt="游戏页面：游戏画面、从可执行文件读出的信息、所选路线，以及对应当前状态的操作按钮" width="900"></p>

### 5. 让每个游戏的 DLSS 保持最新

**DLSS** 页面会列出所有自带 NVIDIA DLSS 文件（超分辨率、帧生成、光线重建）的游戏，并对照 NVIDIA 的最新版本标出每个游戏的版本，即使从未给这个游戏装过 DLSS 5 也会显示。点 **更新** 即可换上新版本，游戏原文件会保留在旁边，随时可用 **恢复原版** 还原。

<p align="center"><img src="docs/screenshots/dlss.png" alt="DLSS 页面：每个游戏的 DLSS 版本与 NVIDIA 最新版本的对比，每个游戏都带更新按钮" width="900"></p>

### 6. 不止于游戏

同一套神经渲染还能用在视频文件、YouTube 直播链接、摄像头，或捕获的屏幕区域上，播放器是工具自动配置的便携版 MPC-HC。**Remix** 页面会找出库中装有 RTX Remix 模组的游戏，在模组自己的渲染器内开启 DLSS 5。**VR** 页面为头显游戏注册 ReShade 的 OpenXR 层：ReShade 能加载进头显画面，但 ReShade 路线的 DLSS 5 处理不会在该画面上运行（#90）。foveated 路线运行的是 CheekyFoveatedDLSS 自己的 NR 处理，VR 中同样可用。视频页面上的 **在任意窗口上运行 DLSS 5**（实验性）可以把处理覆盖到其他程序的窗口或整块显示器上。**Deck** 页面提供 Steam Deck 路线（实验性）和 Linux 版本；**采集** 页面保存每个游戏的开关对比截图、视频片段、基准测试和分享卡片。

<p align="center"><img src="docs/screenshots/deck.png" alt="Deck 页面：Steam Deck 路线的估算帧率、Deck 安装命令、按图形 API 区分的帧生成，以及通过 Apollo 从这台 PC 串流" width="900"></p>

<p align="center"><img src="docs/screenshots/captures.png" alt="采集页面：按游戏库名称分组的视频片段、分享卡片和开关对比截图" width="900"></p>

[视频、YouTube、摄像头](#video-youtube-webcam) · [RTX Remix](#rtx-remix) · [VR](#vr)

<details>
<summary>还有这些</summary>

- **整条链路所需的一切。** 匹配你显卡架构的 `nvngx_dlssnr.dll`、带插件支持的 ReShade、运动矢量着色器、用于 DirectX 9 的 DXVK、供 32 位游戏使用的 64 位辅助进程，以及显卡支持时的帧生成。
- **每个部件都来自它的发布方。** 每个组件都在运行时从各自的发布方获取，版本由工具当天解析。发布包里唯一打包的部件是 Steam Deck 的 NR 运行时（TheAutomatic 的 DLSSNR-AMD，按其自身许可分发）。
- **写入之前就能看到要做什么。** **会发生什么？** 会列出一次安装将写入、备份和移除的每一个文件，但一个文件也不写；**目标帧率** 会根据你最近几次运行实测的数据推算工作区域，说明把握有多大，也不会自行套用任何改动。
- **它会告诉你代价。** 在 optiscaler 和 feeder 的 64 位 D3D11 路径上，它会从插件自己的日志里读回上一次会话的数据——日志记录了模型自身开销就用它，没记录就用帧率——然后打印该设置以及没用到的其他设置每帧要花多少毫秒。
- **它会读取其他人的经历。** 用户自愿分享的结果会汇总成一份列表，工具在安装前读取：一款游戏有五条结果后，你会知道哪条路线成功率最高，以及你选的路线是否更差；某条路线有三条成功结果带实测数据后，你会看到那些会话运行在什么水平。
- **托盘里也能监视。** 打开 **关闭窗口后在托盘中继续监视**（左侧栏底部眼睛图标后的选项）后，关闭窗口会留下一个通知区域图标，结果会以 Windows 通知的形式送达。
- **启动参数。** 每个游戏设置一次；工具每次启动游戏都会带上，**添加到 Steam** 会把它们写进 Steam 快捷方式，**复制命令行** / **复制给 Playnite** 则可以交给其他启动器。
- **基准测试与分享卡片。** **基准测试 60 秒**（feeder 路线）会在你保持同一场景的情况下，先测 30 秒 ReShade 效果开启（DLSS 5 馈送、运动矢量和高光着色器），再测 30 秒全部关闭，给出两者的帧率；**生成分享卡片** 会把开关对比截图、片段中的一帧、帧率、显卡和路线合成一张图放进“图片”文件夹。不会上传任何内容。
- **它知道文件夹里还有什么。** 自带 DLSS 5 的游戏会被建议直接在游戏自己的设置里开启；CheekyFoveatedDLSS、Mod Organizer 2 和 Vortex 都能被识别。如果安装会覆盖 CheekyFoveatedDLSS 的加载器，或者指向的是模组管理器自己的文件夹而不是游戏文件夹，工具会在写入任何内容前停下。
- **驱动更新之后。** NVIDIA 驱动更新后的第一次启动，会列出共享结果显示在新驱动上失败更频繁的已安装游戏；如果共享结果给这些游戏把另一条路线排在首位，也会一并列出那条路线。
- **游戏崩溃时。** 启动即崩溃后，下一次为该游戏安装时会提供 **不启用 DLSS 5 安装**；设置里的 **不启用 DLSS 5 测试** 可以手动做同样的事：所有组件照常安装，只关闭神经渲染，这样若仍崩溃，就不是 DLSS 5 的问题。
- **使用自己的文件。** 游戏设置中的 **你自己的文件** 支持使用你已有的 `nvngx_dlssnr.dll`、OptiScaler 压缩包、ReShade 的 DLL 或 DLSS5-Feeder 插件，并执行与下载相同的校验；卸载和 **全部更新** 也会像对待下载的文件一样处理它们。
- **键盘。** **Ctrl+K** 可跳转到任一页面、游戏或操作；**3.0 新功能** 卡片会列出本版本新增了什么、在哪里。

</details>

> 本仓库只包含安装器及其自有小组件（探针插件、高光着色器、窗口镜像）。这里不重新分发任何游戏文件或 NVIDIA 的二进制文件；其他所有组件都在运行时从原发布方获取。唯一例外是 Steam Deck NR 运行时——TheAutomatic 的 DLSSNR-AMD，按其自身许可打包。[致谢与许可](#credits-licensing)。

<a id="what-dlss5-is"></a>

## DLSS 5 是什么

一个作用在已渲染完成画面上的网络，会重新为画面打光：材质、皮肤、影调。NVIDIA 于 2026 年 9 月 3 日在 NBA 2K27 中随 RTX 50 推出它，另有少数游戏通过 NVIDIA 的 Streamline 支持（其中就有《霍格沃茨之遗》）——遇到这类游戏时工具会在页面上标明。社区通过 ReShade 插件和一个 OptiScaler 分支把它接进了更多游戏，并重新定位运行时，让 RTX 40、30、20 也能运行。本工具就是把这一套配置过程自动化。非官方项目；工具每次运行都会解析各组件当时的版本。

<a id="using-it"></a>

## 使用方法

1. 运行 `dlss5-autopilot.exe`，点 **查找我的游戏**。它会读取 Steam、Epic、GOG、EA、Ubisoft、Battle.net、Rockstar、Amazon、itch、Heroic、Xbox/Game Pass、`D:\Games\*` 文件夹以及 19 种模拟器。其他游戏请点 **扫描** 旁的 **添加游戏**（ctrl+o），然后选择 .exe 所在的文件夹；ctrl+f 可搜索列表。打开 **启动时读取游戏库**（在 **视图** 菜单中，默认开启）后，之后启动会直接显示游戏库；**扫描** → **重新扫描** 会找出自上次扫描以来安装或移除的游戏，**完整重新扫描** 则会像首次扫描一样重新读取每个启动器、游戏文件夹和模拟器位置。
2. 选择游戏。每个游戏都会显示封面（Steam 游戏用 Steam 自己的库封面；其他商店使用 Epic 的目录图，或按游戏名找到的 Steam 商店图；都没有时用可执行文件的图标）和一行状态：已安装、运行正常、需检查、可更新、反作弊——如果已有其他人分享结果，还会显示其中有多少次成功。直接输入即可搜索，方向键和回车同样可用。右键游戏可以隐藏、打开文件夹、选择自定义封面/背景/标志，或移除 DLSS 5；**视图** 里可以重新显示隐藏的游戏并对游戏库排序。
3. 游戏页面会显示读取到的信息——32/64 位、图形 API、来源——以及将要采用的路线。点 **安装**。然后点 **开始游戏**，按下工具提示的按键，结束后点 **生效了吗？**，工具会读取游戏日志并报告结果。**设置** 会就地展开该路线适用的所有选项；对这条路线不起作用的设置不会显示。
   也可以改点 **autopilot**：它会自行安装、启动游戏，读取运行中的游戏加载了哪些 DLL，如果我们的 DLL 不在其中，就尝试下一条路线。实验性功能。

窗口首次启动时会跟随 Windows 语言——英语、简体中文、俄语、西班牙语或葡萄牙语（巴西）——可在 **帮助 > 语言** 中更改。报告、日志和共享结果仍为英文。

日志在底部的抽屉里：拖动边缘可以给它更多空间，点 **弹出窗口** 可以在独立窗口中查看。Esc 会关闭当前打开的内容，再按则返回；Backspace 返回；Ctrl+H 回到游戏页。

**卸载**——位于游戏页面上 **打开文件夹** 旁，也在游戏库中游戏的右键菜单里——只移除写入的内容，还原被替换的内容，其他一概不动。

<a id="route"></a>

## 游戏会分配到哪条路线

<p align="center"><img src="docs/routes.svg" alt="游戏会分配到哪条路线：只有 Radeon 显卡的 PC 一律用 amd（适用于有超分选项的 DirectX 10/11/12 和 Vulkan 游戏）；否则有 RTX Remix 模组用 remix；32 位用 feeder；64 位 DirectX 9 用 renodx-dlss；Vulkan 有 DLSS 用 bridge、没有则用 feeder；OpenGL 和 DirectX 10 用 feeder；DirectX 11/12 有 DLSS 时，D3D12 用 optiscaler（也提供 native 和 neural-upstream），D3D11 用 bridge，没有 DLSS 则用 feeder——616.64 及更新驱动上、且游戏本身没有 DLSS 时改用 standalone，因为 renodx-dlss5 插件在许多游戏中会出错。另有一条只提供、不参与自动选择的 foveated，适用于带 DLSS 的 64 位 D3D11/12 与 Vulkan 游戏，以及 VR 中的 D3D11/12 游戏" width="900"></p>

游戏设置里的 **路线** 下拉框会列出该游戏允许的所有路线，标出推荐项，并标出你的显卡无法运行的路线 *（不适用于本机）*。一旦有其他人分享过这款游戏的结果，它的页面还会显示每条路线在他们那里的表现。

图形 API 从可执行文件的导入表读出，只有一个例外：遇到 d3d9.dll 导入时，会先对照延迟加载表、文件夹里的 D3D12 Agility SDK 以及可执行文件自身的字符串，确认之后才把游戏判定为 DirectX 9，因为很多引擎早就不再用它绘制，却仍保留这个导入。如果导入表里根本没有图形 DLL（引擎在运行时才加载渲染器），工具会读取 exe 内的 DLL 名称、旁边 DLL 的导入表以及其中最大那个 DLL 内的名称，按导入表的优先级排序：任何位置出现 Direct3D 名称都优先于 OpenGL 或 Vulkan，因为支持多种后端的引擎会把它们全列出来，在 Windows 上实际用 Direct3D 绘制。Unity 游戏（exe 旁有 UnityPlayer.dll）默认是 Direct3D 11，除非启动参数带 -force-d3d12、-force-vulkan 或 -force-glcore。导入表也可能撒谎——《R.U.S.E.》链接 D3D11 却用 Direct3D 9 渲染——所以游戏设置里有 **图形 API** 下拉框（自动 / DirectX 9 / 10 / 11 / 12 / Vulkan / OpenGL）；该选择会按文件夹记住。

| 路线 | 是什么 | 适用对象 | 帧率调节 |
|---|---|---|---|
| **native** | Krish 的 `renodx-dlss5` 插件挂钩游戏已有的 DLSS 调用 | 自带 DLSS 的 64 位 D3D12 游戏；RTX 显卡上仍首推 optiscaler，native 一键可达 | 游戏的 DLSS 模式 |
| **neural-upstream** | matiasLombo 的插件在游戏自带的 DLSS 超分 *之前*、以渲染分辨率运行网络 | 自带 DLSS 的 64 位 D3D12 游戏 | 频率（每 1/2/3 帧一次） |
| **optiscaler** | Dagherbou 的 OptiScaler 分支（或 y4my4my4m 的，或 wilsjo2 的——神经渲染放在超分之前运行，这正是它存在的意义——或 wilsjo2 的 RTX 40 多帧生成包，仅限 RTX 40 显卡，或 Janblade 基于 wilsjo2 的分支，摆放位置相同，或 jlrouzies 基于 wilsjo2 的分支，游戏运行期间即时应用 OptiScaler.ini 中的神经渲染设置；超分前版本会运行模型 1-3 遍，即 **模型遍数**）替换超分器，并在其输出上运行模型；不需要 ReShade | 自带 DLSS 的 64 位 D3D11/12 游戏，或带 FSR 2/3 / XeSS 并重定向到 DLSS 的游戏 | **模型分辨率 25-100 %**——开销按平方下降；可选 **帧生成**（FSR 3.1，任意显卡，D3D12） |
| **bridge** | NIGos 的 `dlss5-bridge` 把游戏的 DLSS 接口镜像到一个私有 D3D12 会话上 | 自带 DLSS 的 D3D11 和 Vulkan 游戏；没有 DLSS 时也提供，运动信息来自驱动的光流 | 游戏的 DLSS 模式 |
| **feeder** | jlrouzies-fr 的 `DLSS5-Feeder` 利用 ReShade 的深度缓冲和着色器运动矢量构建 DLAA 接口 | **没有** DLSS 的游戏：D3D10/11/12、Vulkan、OpenGL、32 位（host64 辅助进程；DirectX 8 和 9 走 DXVK） | 工作区域 50-100 %（64 位 D3D11） |
| **standalone-dlssnr** | kibblerz 的插件：自带馈送，可选 DLAA 或 DLSS 超分辨率、帧生成，通过自己的窗口显示 | 64 位 D3D11/12，无论是否自带 DLSS；实验性 | 让游戏运行在原生分辨率以下 |
| **renodx-dlss** | ShortFuse 的插件在进程内挂钩 D3D9/11/12；不需要桥接，也不需要着色器 | 64 位 DirectX 9（gitc-uplift 也可）；据报告在许多其他游戏中会失败 | 游戏的 DLSS 模式 |
| **gitc-uplift** | ghostinthecamera 的 GITC-Uplift 插件自己运行网络，作用于完成后的帧或游戏自带的 DLSS 内部；64 位辅助进程服务 32 位游戏 | DirectX 9-12、Vulkan 和 OpenGL，32 位与 64 位；与其他路线并列提供，不参与自动选择 | 其标签页中的分辨率和遍数 |
| **foveated** | ClarkCheekyKent 的 [CheekyFoveatedDLSS](https://github.com/ClarkCheekyKent/CheekyFoveatedDLSS) 挂钩游戏自带的 DLSS 并做注视点处理，在画面中心运行它自己的 NR 处理；以 `dxgi.dll` 加载（其他程序已有 `dxgi.dll` 时用 `version.dll`），不需要 ReShade | 自带 DLSS 的 64 位 D3D11/12 与 Vulkan 游戏，以及 VR 中的 D3D11/12 游戏；与其他路线并列提供，不参与自动选择 | NR 分辨率 10-100 %、预设、1-3 遍、注视点 NR 开关 |
| **amd** | TheAutomatic 的 DLSSNR-AMD 通过 Vulkan 在 **Radeon** 显卡上运行网络，不使用 NVIDIA 运行时。带 DLSS、FSR 或 XeSS 选项的游戏以 OptiScaler 插件方式接入，其他游戏通过 ReShade | 仅限 Radeon 平台——这时它是唯一路线：DirectX 10/11/12（含 32 位 DX10/11）、带超分选项的 64 位 Vulkan 游戏 | 它自己的 NR Control 菜单（**End**） |
| **remix** | 游戏装有 **RTX Remix** 模组；DLSS 5 在 Remix 运行时内部、其超分器之后运行，不注入任何内容 | 任何旁边有 `.trex` 文件夹的游戏 | Remix 的 Neural Uplift 滑块 |

**会推翻这张图的五种情况。** 只有 Radeon 显卡的 PC 永远得到 *amd*——其他所有路线都需要 NVIDIA 运行时——DLSSNR-AMD 覆盖不到的游戏则没有可用路线。

在 NVIDIA 平台上，只要有 Remix 模组就一律用 *remix*——ReShade 会让 Remix 游戏在画出第一帧之前崩溃。

在 NVIDIA 616.64 及更新驱动上，native、bridge 和 feeder 路线会通过 `renodx-dlss5` 插件访问驱动的 NGX 运行时，而该插件在这些驱动上会在相当多的游戏中出错。工具会在这些路线上把该插件固定到 4.55，这能让大多数游戏通过，但不是全部。对于**本身没有 DLSS** 的游戏——也就是 feeder 的场景——只要提供了 *standalone-dlssnr*（64 位、D3D11 或 D3D12），推荐路线就会转向它：它根本不加载那个插件。自带 DLSS 的游戏不会被改走别的路线——D3D12 用 native 或 optiscaler，D3D11 用 bridge——因为这些路线沿用游戏自己的 DLSS 质量模式，而 standalone 会忽略它；无论哪种情况，安装前警告都会点明驱动。renodx-dlss 路线通过 ShortFuse 自己的插件访问同一运行时，该插件没有这个版本固定，在这些驱动上也没有明确结果。把驱动回退到 616.56 是另一个办法。

共享结果也会影响推荐，适用于自身结果少于五条的游戏：当两条可选路线在相同图形 API、相同 DLSS/FSR/XeSS（或无）类型的游戏中各有 20 条结果，且两者的区间不重叠时，推荐就会改变。打开游戏页面时，日志里会打印原因。

另外，带反作弊的在线游戏（BattlEye、EAC、Vanguard、EA Javelin、HoYoverse、GameGuard、XIGNCODE3、Denuvo Anti-Cheat、PunkBuster、FACEIT、Ricochet、ACE）会在游戏库中被标出，安装前要求确认：ReShade 插件与反作弊无法共存，坚持安装而导致封号的责任由操作者自负。

<a id="frame-generation"></a>

### 帧生成

共三个选项，默认全部关闭：

- **任意 RTX 显卡的帧生成**（optiscaler 路线，D3D12）。OptiScaler 内置 AMD 的 FSR 3.1 帧生成库，工具用已在运行超分器作为输入将其开启。每渲染一帧生成一帧，即 2x，支持 RTX 20 到 50。请关闭游戏自带的帧生成；延迟会增加；HUD 的表现因游戏而异。
- **RTX 40 的多帧生成**（ReShade 路线，D3D12 和 Vulkan）。dashdogy 的 [RTX40MFG-Unlock](https://github.com/dashdogy/RTX40MFG-Unlock) 在内存中把游戏*已有*的 DLSS 帧生成倍率提升到 3x/4x，并使用 Ada 的时间校正；工具通过 [Ultimate ASI Loader](https://github.com/ThirteenAG/Ultimate-ASI-Loader)，以可执行文件导入的代理名称来放置它。仅在 RTX 40 上、且文件夹中有 `nvngx_dlssg.dll` 或 `sl.dlss_g.dll` 时提供。研究性质的功能：更高倍率和 Vulkan 可能卡死或崩溃。倍率在 ReShade 的 **DLSS MFG** 标签页中选择。
- **你自己下载的帧生成文件**（optiscaler 路线，D3D12）。用于通过本项目无权下载的第三方项目，为 RTX 30（dlssg_for_sm86）或 RTX 20/30（DLSS Enabler）开启 DLSS 帧生成——**帧生成文件** → **添加自定义文件...** 选择你下载的 `version.dll`（dlssg_for_sm86 需要把它自己的 `dlssg_sm86.ini` 放在旁边；来自其 `alternatives` 文件夹的代理会保留自己的文件名——请先把 ini 复制到它旁边）。安装会把它们放在游戏旁边并记录下来，OptiScaler 绝不会占用这些文件需要的名字，卸载时会一并移除。工具只使用你提供的那份副本；**清除帧生成文件** 会删除这份副本。实验性功能。

第一个选项在 optiscaler 路线的任何 D3D12 游戏中都有效；第二个只是提高游戏已有的倍率；第三个用的是你自备的文件。NVIDIA 自己的多帧生成仍是 RTX 50 的专属功能。

<a id="keeping-dlss-up-to-date"></a>

## 让游戏的 DLSS 保持最新

游戏自带的 DLSS 版本是发行时的版本，除非开发商推送补丁，否则不会更新。同一款游戏、同一张显卡，更新的 NVIDIA 运行时能让画面更锐利、减少闪烁，工具可以把新版本装进去：

| | 是什么 | 如何选择 |
|---|---|---|
| `nvngx_dlss.dll` | 超分辨率——超分器本体 | 游戏设置中的 **nvngx_dlss** 下拉框，以及 **保留游戏自带的 nvngx_dlss** 开关 |
| `nvngx_dlssd.dll` | 光线重建——路径追踪游戏使用的降噪器 | 独立下拉框，仅对已自带该文件的游戏显示；optiscaler 和 remix 路线不显示，因为它们的安装无法作用于它 |
| `nvngx_dlssg.dll` | 帧生成 | 路线需要时获取，除非游戏自带且开启了 **保留游戏自带的 nvngx_dlss** |

这三个文件都来自 NVIDIA 自己的仓库，按其发行标签读取；下载内容会先校验是否为 64 位 Windows DLL，然后才会覆盖任何文件。游戏原文件会被备份，卸载时还原。光线重建下拉框默认为 **保留游戏自带的**。**nvngx_dlss** 下拉框默认为 **自动**——NVIDIA 最新的官方版本——而 **保留游戏自带的 nvngx_dlss** 开关（默认开启）决定自带 DLSS 的游戏是否保留原文件。

每次安装所用的组件版本都会被记录，**检查版本** 会把这份记录与发布方当前提供的版本对比：如果某个游戏的 DLSS——或 ReShade、神经渲染运行时、OptiScaler——有了更新，就会标记为 **可更新**，并显示需要重新安装几个组件（可能是更新的版本，也可能是同一个版本但包变了）。游戏更新或“验证文件”删除了工具写入的文件时，同样会标记为 **可更新**。在游戏页面点 **更新** 会获取所有组件的最新版本，同时保留你的设置和备份。

替换文件有两点需要知道：验证文件的启动器会把原文件放回去；在线游戏的反作弊可能把改动过的文件视为篡改。凡是在线游玩的游戏，这些选项请保持“保留游戏自带的”。

<a id="the-dlss-page"></a>

### DLSS 页面

左侧的 **DLSS** 页面为游戏库中的每个游戏统一维护这三个文件，包括从未安装过 DLSS 5 的游戏。它会列出每个自带其中任一文件的 64 位游戏、游戏当前版本与 NVIDIA 最新版本（`3.7.20 -> 310.9.1`），并标出落后的游戏。工具会在启动几秒后读取游戏；打开该页面时，如果上次读取已是前一天，或库中还有未读取的游戏，也会重新读取；**再次检查** 可以立即读取。每行的 **更新** 会替换该游戏的文件；**全部更新** 会处理所有落后的游戏，但反作弊游戏、正在运行的游戏以及标记为 **保留自带** 的游戏除外（链接位于每个游戏 **更新** 下方；点 **允许更新** 可恢复）。游戏原文件会以 `<name>.dlss5-dlss-original` 的名字保留在新文件旁，替换记录写入游戏文件夹中的 `dlss5-dlss-update.json`，**恢复原版** 可还原游戏自己的文件。页面读取过某个游戏后，该游戏自己的页面也会显示类似 `dlss 3.7.20 -> 310.9.1  更新` 的一行，点击即可执行同样的更新。

DLSS 页面与 DLSS 5 安装共用这些文件：

- 被 DLSS 5 安装替换过的文件会显示 **由 DLSS 5 安装设置**，需要在游戏设置中更改，而不是在此页面；
- 在 DLSS 页面更新过的文件之上再安装 DLSS 5，会把更新后的文件当作“恢复目标”保留下来，因此卸载 DLSS 5 后更新依然保留；
- 在 DLSS 5 叠装其上时点 **恢复原版**，会把游戏原文件交给 DLSS 5 安装，随后卸载 DLSS 5 时再还原；如果该文件在更新后又被改动，页面会要求先卸载 DLSS 5。

不提供的功能：32 位游戏。正在运行的游戏会被拒绝，直到关闭为止——Windows 不允许替换被程序打开的文件。带反作弊的游戏只有在弹出明确点名反作弊的确认问题后才会更新；如果是在线游戏，请不要更新。启动器把原文件放回去后，页面不再动它，并把它重新列为游戏自己的文件。还原或更新时若遇到既不是游戏原版、也不是页面写入的版本的文件，会把它以 `<name>.dlss5-dlss-displaced-<time>` 的名字保留在运行时旁边，而不是删除。

<a id="where-files-come-from"></a>

## 文件从哪里来

神经渲染本身并不在 NVIDIA 的 SDK 里。`nvngx_dlssnr.dll` 来自与你的显卡匹配的社区构建，下一节讲的就是这个。

<a id="your-graphics-card"></a>

## 你的显卡

`nvngx_dlssnr.dll` 按架构分别编译。NVIDIA 的官方构建是面向 RTX 50 的 FP8 版本，社区把它重新定位到了更早的显卡上。工具会检测显卡，选择匹配的构建，然后在安装前打开文件，核对其 CUDA fatbin 记录与显卡是否匹配。

| 显卡 | 构建 | 开销 |
|---|---|---|
| RTX 50 | NVIDIA 官方 `310.8.0` | 全速 |
| RTX 40 | 社区 `310.8.0-RTX40`，sm_89 | 中等 |
| RTX 20 / 30 | 社区 `310.8.SF` / `SF-v2`，FP16 | 较重——模型分辨率 100 % 时约为一半帧率；请调节该选项 |
| GTX（含 GTX 16） | - | 无法运行 |
| Radeon RX 9000（RDNA4） | **amd** 路线 | DLSSNR-AMD 的主要目标 |
| Radeon RX 7000、700M/800M（RDNA3 / 3.5） | **amd** 路线 | 实验性 |
| 更早的 Radeon（RX 6000 及以前） | - | DLSSNR-AMD 的 Windows 包不支持；本工具只在 Steam Deck 上使用其 RDNA 2 移植版 |
| Intel | - | 无法运行 |

在 Radeon 显卡上，工具会安装 TheAutomatic 的 [DLSSNR-AMD](https://github.com/TheAutomatic/DLSSNR-AMD)，它通过 Vulkan 计算运行同一个网络。其模型在安装时由 DLSSNR-AMD 自带的提取器从 NVIDIA 的 `nvngx_dlssnr.dll` 310.9.16 中读出；那个 DLL 只为此下载，绝不会被加载。带 DLSS、FSR 或 XeSS 选项的 64 位游戏以 OptiScaler 插件方式接入（**End** 打开 NR Control，**Insert** 打开 OptiScaler 菜单）；其他 DirectX 10/11/12 游戏通过 ReShade 加着色器运动矢量接入。没有超分选项的 DirectX 9、OpenGL 和 Vulkan 游戏不在支持范围内：DLSSNR-AMD 只能通过它自己的 Vulkan 层触达这些游戏，而本工具不安装该层。同时装有 NVIDIA 显卡的电脑仍走 NVIDIA 路线。

在任何显卡上，单独替换 DLL 都不会有效果：游戏必须*主动请求*神经渲染。只有自带 DLSS 5 的游戏会这么做（NBA 2K27，以及少数通过 NVIDIA Streamline 支持的游戏，如《霍格沃茨之遗》）；对其他所有游戏，这个请求由插件或 OptiScaler 发出。

<a id="roadmap"></a>

## 路线图

主要项目及最新进展对应的议题。Deck 上的进展发布在其跟踪议题 [#1099](https://github.com/Kizzuwatnaa/DLSS5-Autopilot/issues/1099) 中。

| 项目 | 状态 |
|---|---|
| Steam Deck（在 Deck 本机上） | 3.0 加入，实验性。`dlss5-autopilot-linux deck install <game>` 可在 Deck 上完成配置：TheAutomatic 的 [DLSSNR-AMD](https://github.com/TheAutomatic/DLSSNR-AMD) 分支 `dlssnr_rdna2_port_evaluation`（RDNA 2 移植由 Haoz 完成，基于 Matheus Ferreira de Souza 的工作；DLSSNR-AMD 基于 mochizuki0323 的 DLSSNR-AMD），加上我们的一组补丁——int8 ViT 内核、更低的分辨率下限以及每 N 帧运行一次网络。这些补丁未开启时运行时保持 TheAutomatic 的原始构建；安装器会把三项全部打开。模型在 Deck 上由 NVIDIA 的 `nvngx_dlssnr.dll` 现场生成，该文件由工具下载，从不随包分发。FSR 超分和帧生成通过 OptiScaler 实现，装有 Decky 插件时则用 PancakeTAS 的 [lsfg-vk](https://github.com/PancakeTAS/lsfg-vk)。默认每 2 帧以 256x160 运行一次网络，中间帧沿运动矢量延续上一次的修改；缩放比例、间隔和帧生成需手动设置（`--scale`、`--interleave`、`--fg`）。按 40 fps 的游戏估算（估算值，并非实测）：每帧 NR 24-26 fps；每 2 帧 30-32 fps，加 2x 帧生成 61-63 fps；每 3 帧 33-34 fps，加 2x 帧生成 66-68 fps。Deck 上的首批实测帧率会更新在 #1099。 |
| Linux（Proton），NVIDIA | 3.0 加入，实验性。`dlss5-autopilot-linux` 会查找 Steam、Heroic 和 Lutris 游戏，并安装 renodx 路线或 feeder 的辅助模式。辅助模式需要 DLSS5-Feeder PR #162，该 PR 尚未进入 feeder 正式版；在那之前，这条路线画不出任何内容。 |
| 通过串流使用 Steam Deck | 支线，实验性：游戏在装有 DLSS 5 的 PC 上运行，通过 [Sunshine](https://github.com/LizardByte/Sunshine) 或 [Apollo](https://github.com/ClassicOldSong/Apollo) 加 [Moonlight](https://github.com/moonlight-stream/moonlight-qt) 串流到 Deck。**Deck** 页面可以把游戏加入 Sunshine 的列表。 |

<a id="in-the-game"></a>

## 游戏内操作

下表按键为默认值。没有 Insert 或 Home 键的键盘根本无法打开覆盖层，所以游戏设置里的 **覆盖层按键** 可以同时改绑 ReShade 和 OptiScaler 的按键，之后工具打印的所有说明都会换成你选的键。Pause 和 Scroll Lock 是为完全没有导航键区的键盘准备的。

| 路线 | 按键 |
|---|---|
| optiscaler | **Insert** 打开覆盖层；神经渲染已经开启 |
| native · bridge | **Home** → DLSS 5 标签页 → 开启神经渲染（插件 4.6+ 中 F5 可切换）；保持游戏自带的 DLSS 开启 |
| neural-upstream | **Home** → NR Pre-Upscale 标签页；保持游戏自带的 DLSS 开启；使用 DLSS 帧生成时把频率设为 Quality |
| feeder | **Home** → 勾选 `LUMENITE: Kernel 2.0`（或 VORT）和 `DLSS 5 Feed`，运动矢量来源放在馈送上方（使用内置运动矢量时只勾 `DLSS 5 Feed`）→ DLSS 5 面板 → 开启。**Alt+C** 打开 feeder 自己的菜单（feeder 2.0.0 及以上）。32 位游戏和辅助模式：面板是游戏旁边独立的辅助窗口 |
| renodx-dlss | **Home** → RenoDX DLSS 标签页；已默认开启 |
| remix | **Alt+X** → Developer Settings → Post-Processing → Enable Neural Uplift |
| standalone-dlssnr | **F10** 对比 |
| gitc-uplift | **Home** → GITC Uplift 标签页 → 勾选 **Enable**；顶部的卡片会显示它是否在运行 |
| foveated | 保持游戏自带的 DLSS 开启；**F8** 打开它自己的菜单，设置由它自己保存；**Alt+Shift+>** 切换其 NR |
| amd | OptiScaler 插件：在游戏中开启 DLSS、FSR 或 XeSS，**End** 打开 NR Control。ReShade：**Home** → Add-ons → DLSSNR-AMD |

通用要求：关闭 MSAA/SSAA。请**先**设好分辨率和显示模式，再开启神经渲染——该功能是针对单一后台缓冲区尺寸构建的，会话中途重建正是崩溃的来源。同理，优先使用无边框而不是独占全屏。ReShade 覆盖层里出现 *"No .fx files found"* 在插件路线上是正常的；起作用的是插件标签页。

<a id="settings"></a>

## 值得了解的设置

- **工作区域**（滑块；在 optiscaler 路线上，其 ini 和日志把它称为模型分辨率，指的是同一个调节项）：75 % 的开销约为 100 % 的一半，50 % 约为四分之一。画面仍保持完整细节，只是模型贡献的部分以较小尺寸计算。
- **nvngx_dlssnr**（神经渲染运行时）：在 NVIDIA 显卡上，auto 会安装 310.8。310.9.16 采用更小的模型并默认使用；在 RTX 4060 Ti、2560x1440 下，它的 GPU 耗时比 310.8 少约三分之一（在单张画面上离线测得，并非游戏内实测）。`310.9.16` 包含面向 RTX 20 至 50 的代码；`310.9.16-nvidia` 是 NVIDIA 官方文件，仅支持 RTX 50。两者画面略有差异；在 optiscaler 路线上，模型预设 *Original* 可切回 310.8 模型。32 位游戏请保持在 auto：已有报告称首次神经帧就会崩溃。
- **feeder 版本**：最新正式版、最新预发布版，或某个确切版本（最新版把游戏弄坏时用）。0.8 之前的版本搭配插件 4.55，工具会自动固定该版本。OpenGL 游戏固定用 4.60（4.70 在 GL 上会卡住）。
- **运动矢量**（feeder）：默认用 LumeniteFX Kernel；OpenGL 上用 **VORT Motion**（光流），因为 LumeniteFX 读不到数据——工具会安装所选的那一个并把它放在馈送上方。**内置**（feeder 2.0.0 及以上，不支持 Direct3D 10 和 Vulkan）使用 `DLSS5_Feed.fx` 内部的估计器：无需下载，也没有第二个技术项。
- **在辅助进程中运行 DLSS**（feeder，64 位游戏，feeder 1.18.0 及以上）：DLSS 在 `host64\dlss5-feed-host64.exe` 中而不是游戏进程内运行，适用于游戏进程无法启动 DLSS 的情况。此时工作区域为 100 %。
- **配置**：把各项调节参数按名称保存；内置 Quality / Balanced / Performance 三档。
- **帧率上限**（optiscaler）：通过 OptiScaler 的 `FramerateLimit` 把游戏限制在 30 到 240 fps；默认关闭。
- **保护高光**（feeder、bridge；位于 **画面风格** 组）：在神经渲染之后再加一个着色器，防止明亮的天空、灯光和火焰被压平，可调 **强度** 和 **起始亮度**。
- **游戏内探针**：所有 ReShade 路线默认开启；ReShade 覆盖层中的 **DLSS 5 Autopilot** 标签页和基准测试都需要它。
- **启动参数**：工具每次启动游戏时附加；**添加到 Steam**、**复制命令行** 和 **复制给 Playnite** 可以把它们带给启动器。
- **启动时读取游戏库**（游戏库的 **视图** 菜单）：关闭后完全不扫描——*重新扫描* 和 *添加游戏* 仍然可用。扫描从不遍历整个磁盘（启动器注册表、`XboxGames`、名为 Games 之类的文件夹、模拟器位置），也会跳过可移动磁盘。找到的结果保存在 `%LOCALAPPDATA%\dlss5-autopilot\library.json`，之后的启动可以立即显示列表；磁盘上已发生变化的游戏会重新读取。**重新扫描** 向启动器询问已安装内容，只读取没见过的游戏；**完整重新扫描** 会遍历所有位置，包括模拟器。
- **侧栏页面**（游戏库的 **视图** 菜单）：视频、Remix 和 VR 可以从侧栏隐藏或恢复；在侧栏中右键这些页面同样可以隐藏。
- **目标帧率 _ fps**（optiscaler，以及 feeder 的 64 位 D3D11 路径——也就是工作区域滑块适用的同样两条路线）：填入想要的帧率，工具会根据这款游戏最近几次运行的实际测量推算需要的工作区域。它会说明把握有多大，并且从不自行套用任何改动。
- **工作区域的代价。** 在同样这两条路线上，每次会话结束（无论是否设了目标帧率）都会输出：

  ```
  === 工作区域在这里的代价 ===
  > 在这款游戏、这张显卡上：
  >    50%     模型耗时 1.8 ms
  >    75%     模型耗时 4.0 ms
  >   100%     模型耗时 7.2 ms   （本次会话）
  > 这条路线只记录模型开销，不记录帧率，所以这里没有 fps——只有这个调节项本身的代价。
  ```

  帧时间可以分成调节项影响不到的部分和随面积增长的部分。在 OptiScaler 路线上，模型自身的开销记录在它的日志里，一次会话就够——但没有 fps 列。在 feeder 路线上需要两次工作区域相差至少五个百分点的会话，之后每行还会带上推算出的帧率。在 feeder 上，毫秒数包含所有随工作区域增长的部分——模型和馈送合计——因为这条路线本身不记录模型开销。
- **覆盖层按键**：ReShade 默认用 Home 打开面板，OptiScaler 用 Insert。两个键都没有的键盘可以在这里另绑一个键，设置一次对所有游戏生效——可选 Home、Insert、End、Delete、Page Up、Page Down、Backspace、F9 到 F12、Pause 或 Scroll Lock。在 standalone 路线上，F10 是插件自带的对比键，所以在那里选 F10 会让同一个键承担两项功能，工具会提示这一点。
- **nvngx_dlss** 与 **光线重建**：游戏自带的 DLSS 运行时，可替换为更新版本——见[让游戏的 DLSS 保持最新](#keeping-dlss-up-to-date)。
- **会发生什么？** 会列出一次安装将写入、备份和移除的内容，但不会写入任何文件。
- **前 / 后对比** 会把最近两张 ReShade 截图并排显示。
- **检查版本**：对照发布方当前提供的版本，检查之前配置过的游戏——DLSS、ReShade、神经渲染运行时、OptiScaler——并给游戏标上 **可更新**，同时显示有几个组件需要重新安装。
- 工具会自我更新：新版本在后台下载，SHA-256 会与 GitHub 公布的 `SHA256SUMS.txt` 核对，然后窗口会提供一键重启。把 `%LOCALAPPDATA%\dlss5-autopilot\settings.json` 中的 `"auto_update": false` 可改为手动更新。

<a id="video-youtube-webcam"></a>

## 视频、YouTube、摄像头

馈送并不关心帧是谁画出来的。左侧栏的 **视频** 页面会把便携版 MPC-HC 下载到你选择的文件夹，把渲染器设为 D3D11，然后像对待游戏一样把 DLSS 5 装进去。打开文件、粘贴 YouTube 链接（通过 yt-dlp 实时播放，或先下载再播放）、用 **选择视频并渲染** 离线渲染一段视频，或者对准摄像头。播放时按 **F6** 开关效果。神经渲染会重绘整个窗口，包括菜单——文字看起来会像手写的一样。

**屏幕上的任何内容。** **屏幕** 这一项会捕获桌面的一部分（显卡上的 Desktop Duplication、NVENC、30 fps），再以约半秒的延迟经 DLSS 5 播放出来：浏览器里的 YouTube 或 Twitch、模拟器、视频通话、带反作弊的游戏都可以。两种方式：**屏幕**——单显示器时捕获屏幕左侧 62 %，播放器停靠在右侧置顶；双显示器时捕获整块屏幕，播放器放到另一块上。**窗口**——从列表中捕获单个窗口，无论它在哪、被什么遮挡，所以播放器可以全屏盖在它上面。不会向来源注入任何东西；这个延迟决定了它适合观看，不适合游玩。

**在任意窗口上运行 DLSS 5**（实验性）会把一个可点击穿透的副本覆盖到某个窗口或整块显示器上，feeder 路线装在镜像自己的文件夹里，绝不会装进游戏。它与所显示的内容共用显卡，因此游戏运行时会拒绝启动——游戏请使用各自的安装。`Ctrl+Alt+Shift+M` 可关闭它；命令行用法为 `--mirror "窗口标题"` 或 `--mirror "screen 1"`。

<a id="rtx-remix"></a>

## RTX Remix

Remix 模组用路径追踪重制老的 DirectX 8/9 游戏。安装好模组后，它的运行时就位于游戏旁的 `.trex` 文件夹中；点 **重新扫描**，游戏会出现并自动选中 *remix*，**安装** 会做三件事：把匹配的 `nvngx_dlssnr.dll` 放进 `.trex`，在 `rtx.conf` 中加一行，以及——只有你打开 **替换 Remix 运行时** 时——用一个支持 DLSS 5 的社区运行时替换没有神经渲染的运行时（原文件会备份；实验性功能，可能撤销模组自带的修复）。

左侧栏的 **Remix** 页面会列出库中装有模组的游戏，并列出工具已知的所有项目；对于在自己发布页上提供完整 zip 安装包的两个项目——**GTA IV** 和 **NFS Underground 2**——如果游戏在库中，列表会提供 **下载并安装**。不做任何镜像；其他项目都只是链接。

<details>
<summary>已知 Remix 项目</summary>

| 游戏 | 模组 |
|---|---|
| Portal with RTX · Portal: Prelude RTX · Half-Life 2 RTX | 官方，已是 Remix |
| Grand Theft Auto IV | [xoxor4d/gta4-rtx](https://github.com/xoxor4d/gta4-rtx)——这条路线以此模组为测试对象 |
| Need for Speed: Underground 2 | [Ekozmaster/NFSU2-RTX-Remix](https://github.com/Ekozmaster/NFSU2-RTX-Remix) |
| Garry's Mod | [Xenthio/garrys-mod-rtx-remixed](https://github.com/Xenthio/garrys-mod-rtx-remixed) |
| Deus Ex | [onnoj/DeusExEchelonRenderer](https://github.com/onnoj/DeusExEchelonRenderer) |
| Thief Gold | [Night1099/thief-gold-rtx-remix](https://github.com/Night1099/thief-gold-rtx-remix) |
| Morrowind | [BrunchyChineapple/Morrowind-RTX-Remix-source](https://github.com/BrunchyChineapple/Morrowind-RTX-Remix-source) |
| Vampire: Bloodlines | [CattoSalad/VTMB-RTX-Remix](https://github.com/CattoSalad/VTMB-RTX-Remix) |
| Prince of Persia: Sands of Time | [kaminoer/pop-sot-rtx](https://github.com/kaminoer/pop-sot-rtx) |
| Saints Row 2 · Saints Row: The Third | [BRAGme/sr2-rtx-remix-proxy](https://github.com/BRAGme/sr2-rtx-remix-proxy) · [PurrsianMilkman](https://github.com/PurrsianMilkman/Saints-Row-The-Third-RTX-REMIX-compatibility-mod) |
| Red Faction · Total Overdose · Assassin's Creed II | [BRAGme/RedFaction-RTX](https://github.com/BRAGme/RedFaction-RTX) · [Utkar5hM](https://github.com/Utkar5hM/TotalOverDoseRTXRemix) · [Kamzik123/ac2-rtx](https://github.com/Kamzik123/ac2-rtx) |
| Populous: The Beginning · Silent Storm · Dungeon Keeper 2 | [xmarre](https://github.com/xmarre/Populous-3-RTX-Remix) · [WormSlayer](https://github.com/WormSlayer/silent-storm-rtx) · [mencelot](https://github.com/mencelot/dk2-dxwrapper-with-path-tracing-support) |
| GTA: Vice City · Cry of Fear · Chess Titans | [GmanRO](https://github.com/GmanRO/GTA-VICE-CITY-RTX-REMIX-.ASI-compiled-within-linux-) · [michaelabilliot](https://github.com/michaelabilliot/CryofFear_RTX-REMIX) · [Kamilkampfwagen-II](https://github.com/Kamilkampfwagen-II/Chess-Titans-RTX) |

更多见 [ModDB](https://www.moddb.com/rtx)。有模组不代表就能运行得好。
</details>

<a id="vr"></a>

## VR

OpenXR 的 VR 游戏通过 OpenXR 运行时绘制头显的两只眼睛画面；桌面上的窗口只是它的镜像。代理 DLL 或 Vulkan 层只能作用于这个镜像，所以头显里什么都看不到。ReShade 的 **OpenXR 层** 是唯一能触达双眼画面的方式，窗口里的 **VR** 页面管理的正是它：

- 当前用户是否注册了某个层，以及它是本工具写入的还是 ReShade 自己安装程序写入的；
- 库中哪些游戏自带 `openxr_loader.dll`——这是从磁盘上能读到的、游戏确实走 OpenXR 的唯一证据；
- 用于移除我们注册项的按钮。

它是游戏安装的一部分：在 64 位游戏的设置中勾选 **VR 头显（OpenXR 层）**。注册是按用户而非按游戏生效的。只支持 OpenVR/SteamVR 的游戏无法通过这一层触达。**头显模式（无代理 DLL）**（实验性）只通过该层加载 ReShade，游戏 exe 旁不放任何 DLL——此时显示器上的窗口不会有 ReShade。**VR** 页面还会列出已注册的 CheekyFoveatedDLSS OpenXR 层。

在头显中，该层能够加载，ReShade 也能看到游戏的 OpenXR 交换链（#90，Quest 3）。但 ReShade 路线的 DLSS 5 处理不会作用到那个画面上：feeder、standalone 插件和 GITC-Uplift 都没有 OpenXR 代码，而在 #90 中馈送启动后就停止了。这个勾选框让 ReShade 进入头显画面，而不是 DLSS 5。

**foveated** 路线是另一条路：CheekyFoveatedDLSS 运行它自己的 NR 处理，据其作者说明可用于 OpenXR、OpenVR 和 Oculus 会话。用于 OpenXR 时需要它自己的安装程序（其发布页中的 `CheekyOpenXRSetup.exe`），本工具不会运行它。从头显分享的结果会像其他结果一样进入共享结果。
[完整细节见 docs/vr.zh-CN.md](docs/vr.zh-CN.md)

<a id="when-it-does-not-work"></a>

## 出问题时

**生效了吗？** 会读取 `ReShade.log`、`dlss5-feed.log`、`OptiScaler.log`、`dlss5-bridge.log`、DXVK 和 Remix 的日志、工具监视运行期间游戏加载过的模块，以及游戏没留下任何日志时的 Windows 应用程序错误记录，并指出原因。游戏关闭时，监视器同样会读取这些日志和 Windows 的崩溃记录。

<details>
<summary>游戏启动一秒后关闭，没有任何提示</summary>

有些游戏在 ReShade 挂钩 Direct3D 的瞬间就会退出（已知的有《合金装备 V》）。工具会让这类游戏走 **DXVK**：游戏在 Vulkan 上渲染，ReShade 作为 Vulkan 层在其外部加载。任何 D3D11 游戏都可以在设置中勾选 **通过 DXVK 运行（Vulkan）** 或加 `--dxvk` 走这条路；DirectX 9 则总是如此。此时请使用无边框模式——独占全屏下 Alt+Tab 会重建交换链，第二次创建特性时就会崩溃。
</details>

<details>
<summary>桌面镜像有变化，VR 头显里没有</summary>

OpenXR 的 VR 游戏通过 OpenXR 绘制头显画面，桌面窗口只是它的镜像，而代理 DLL 或 Vulkan 层只能作用于镜像。在游戏设置中勾选 **VR 头显（OpenXR 层）**（或加 `--vr`）会额外注册 ReShade 的 OpenXR 层，从而挂钩头显显示的画面。ReShade 能在那里加载；但 ReShade 路线的 DLSS 5 处理不会作用于头显画面（#90），头显里看到的仍是游戏自己的画面。OpenVR/SteamVR 游戏无法通过它触达。foveated 路线（CheekyFoveatedDLSS）可以在头显中运行自己的 NR 处理，详见 [VR](#vr)。和 Vulkan 层一样，它是按用户全局生效的，最后一次 VR 卸载会将其移除。
</details>

<details>
<summary>笔记本：游戏必须用 NVIDIA 显卡绘制</summary>

在同时有 NVIDIA 显卡和第二块 GPU 的机器上——笔记本，或开启了核显的台式机——Windows 会按程序选择 GPU，而 DLSS 5 只存在于 NVIDIA 显卡上。安装会把 Windows 的图形设置（设置 > 系统 > 显示 > 图形）中该游戏设为“高性能”；在用到它的 feeder 安装中（32 位游戏、辅助模式），还会为 `host64` 中的辅助程序设置。那里已有的选择不会被改动，卸载时只要该设置仍是“高性能”就会将其移除。在游戏设置中关闭 **使用 NVIDIA 显卡（Windows 设置）**，或使用 `--no-gpu-pref`，可以跳过此步骤；在关闭状态下重新安装，会撤销之前安装所做的设置。
</details>

<details>
<summary>驱动 616.64 或更新：一切都能加载，但画面毫无变化</summary>

NVIDIA 的 DLSS 5 首发驱动把神经特性直接接入运行时，`renodx-dlss5` 4.6/4.7 插件在那里每次求值都会出错（据 feeder 作者实测：4.7 通过 0/300，4.55 通过 300/300）。插件下拉框设为 *自动* 时，工具会在这些驱动上安装 4.55；从列表中手动选择的版本则按所选使用。这是绕路而不是修复——有些游戏在 4.55 上也会出错。

对于 64 位 D3D11 或 D3D12 游戏，在回退驱动之前值得先试 **standalone** 路线：它使用自己的馈送，不加载 `renodx-dlss5`。它是实验性的，兼容性列表上关于它的证据正在积累。bridge 路线在内存中绕开了这个错误（dlss5-bridge 1.4.9）。把驱动回退到 616.56 是更可靠的验证，616.56 搭配任何版本都正常。在这些驱动上，ReShade.log 中出现 `Failed to find NVSDK_NGX_..._EvaluateFeature` 并不表示驱动太旧——升级驱动解决不了这个问题。
</details>

<details>
<summary>所有信息都说成功，画面却始终不变</summary>

带边框的窗口会让交换链等于客户区——1920x1071 而不是 1920x1080——于是每份日志都报告成功，神经渲染的结果却永远不会显示在屏幕上。请使用无边框或独占全屏，并设为显示器原生分辨率，然后按 F6。已在 32 位 DirectX 9 游戏中出现。
</details>

<details>
<summary>“ReShade Vulkan layer is not registered”</summary>

DirectX 9 和 Vulkan 游戏通过 Vulkan *层* 加载 ReShade——它是注册表项而不是文件。32 位游戏需要 32 位层，而 ReShade 自己的安装程序只注册 64 位层。重新安装一次即可：工具会补上缺失的层并在日志中说明。
</details>

<details>
<summary>原本生效，改动显示设置后失效</summary>

这套接口建立在 ReShade 的深度缓冲之上，并与后台缓冲区匹配。无边框与全屏切换、Windows 缩放或低于 100 % 的渲染比例，都可能导致没有选中任何深度缓冲。请在 ReShade → Add-ons → 深度缓冲列表中确认选中了一项；如果一项都没选，请关闭 *Use aspect ratio heuristics*。
</details>

<details>
<summary>Capcom RE Engine 游戏在 ReShade 加载瞬间崩溃</summary>

RE Engine 在多个作品中拒绝 ReShade 的插件支持，带有 Denuvo 时最严重（《生化危机：安魂曲》）。工具能识别该引擎，并优先安装 **REFramework**；它会在引擎自己的检查之前加载。不保证对所有作品或更新都有效。
</details>

<details>
<summary>杀毒软件隔离了文件</summary>

`renodx-dlss5.addon64`、`nvngx_dlssnr.dll` 和 OptiScaler 都是未签名、较新、不常见且会挂钩图形 API 的文件——启发式扫描要找的正是这些特征。工具会注意到文件缺失并指出文件名；请恢复它并把游戏文件夹加入排除项。下载因 `SSL: DECRYPTION_FAILED` 中断，通常是杀毒软件或 VPN 在拦截 HTTPS 连接；请为工具关闭它们。
</details>

<details>
<summary>工具没有列出我的游戏</summary>

并非所有启动器都在注册表中，扫描时被占用的可执行文件（杀毒软件、更新程序、OneDrive 占位文件）也无法读取。**打开日志文件**（**帮助** 菜单）可以看到每个商店返回了什么；**添加游戏**（**扫描** 旁）总是可用。Xbox/Game Pass：有些游戏只保护可执行文件，旁边的文件仍然可写。这类游戏请在设置中选择 **架构**，并在那里核对 **图形 API**（两者都按文件夹记住）。如果 Windows 拒绝写入文件夹本身，只有发布方允许模组的游戏才能在 Xbox 应用里看到 *启用模组*（或 *管理 > 文件 > 浏览*）——打开它并点 **重新扫描**。没有这个开关就无法改动文件夹，此时可以改装 Steam 版游戏。
</details>

<details>
<summary>自己读日志</summary>

| 日志行 | 含义 |
|---|---|
| `feature ready … DLAA` | 接口已建立 |
| `frame N delivered` | 帧正在被处理 |
| `MV probe … N% non-zero` | 移动画面时不应为 0 % |
| `CreateFeature raised exception 0xC0000005` | 插件与 feeder 版本不匹配，或运行时与显卡不匹配 |
</details>

遇到 bug：**报告问题**（在游戏结果界面或 **帮助** 菜单中）会问两个问题——游戏有没有启动、发生了什么——然后打开一个已经填好的 GitHub issue，包含版本、显卡、驱动、游戏、路线、最近一次诊断、日志尾部，以及 Windows 记录了崩溃时的出错模块。完整报告会先保存成文件并复制到剪贴板；内容太长放不进链接时，页面会保留开头部分，窗口则会说明如何粘贴完整报告。**复制报告** 和 **保存 zip**（报告连同日志）会留在结果界面。不会自动发送任何内容——你会在浏览器里看到它，然后自行决定。

**分享结果** 对兼容性列表做同样的事：游戏名和可执行文件、路线与版本、图形 API、游戏是否自带 DLSS/FSR/XeSS、显卡与驱动、本工具版本、是否生效、诊断得出的一句话结论，以及（如果本次会话有测量数据）运行时的工作区域、每帧花在随工作区域增长的部分上的毫秒数，以及帧率。OptiScaler 上是模型自身的开销；feeder 上是模型加馈送的合计。它还会带上安装游戏时的设置（遍数、风格、预设、运动矢量、工作区域、dlssnr 版本、OptiScaler 版本、帧生成开关），以及基准测试后的两个帧率和测试时的分辨率与时长。没有路径，没有用户名，没有其他内容。当日志无法显示 DLSS 5 是否运行过——例如路线不记录帧——会采用你在探针标签页里的回答，或者直接问你，结果中会注明这是你的回答。这些结果会汇总成一个文件，工具在安装前读取；一款游戏有五条结果后，下一位玩家会被告知哪条路线成功率最高，以及所选路线是否更差。issue 在读取后立即关闭——它是一份记录，不是 bug 报告——但依然计入统计。

所有共享结果，按游戏、显卡、驱动和版本分类：[兼容性列表](https://kizzuwatnaa.github.io/DLSS5-Autopilot/)（也在工具的 **帮助** 菜单中），以及[每款游戏一页](https://kizzuwatnaa.github.io/DLSS5-Autopilot/games/)。不是用本工具配置的游戏、或来自其他电脑的日志：[日志诊断](https://kizzuwatnaa.github.io/DLSS5-Autopilot/doctor/)（同样在 **帮助** 菜单中）。

<a id="command-line"></a>

## 命令行

```
dlss5-autopilot.exe "D:\Games\Game"                 install（安装）
dlss5-autopilot.exe "D:\Games\Game" --check         detect only, write nothing（只检测，不写入）
dlss5-autopilot.exe "D:\Games\Game" --remove        uninstall（卸载）
dlss5-autopilot.exe "D:\Games\Game" --route feeder  native, upstream, optiscaler, renodx, bridge, feeder, standalone, uplift, remix, amd, foveated
dlss5-autopilot.exe "D:\Games\Game" --route remix --remix-swap   replace a Remix runtime that has no neural pass（替换没有神经渲染的 Remix 运行时）
dlss5-autopilot.exe "D:\Games\Game" --dxvk          run the game on Vulkan through DXVK (--no-dxvk turns the automatic choice off)（通过 DXVK 让游戏在 Vulkan 上运行；--no-dxvk 关闭自动选择）
dlss5-autopilot.exe "D:\Games\Game" --vr            register ReShade's OpenXR layer as well (VR, OpenXR games; experimental)（同时注册 ReShade 的 OpenXR 层；VR、OpenXR 游戏；实验性）
dlss5-autopilot.exe "D:\Games\Game" --no-gpu-pref   leave Windows' graphics setting alone (two-GPU machines)（不改动 Windows 图形设置；双显卡机器）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --opti-build y4my4my4m   another OptiScaler build than Dagherbou's（改用 Dagherbou 之外的 OptiScaler 构建）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --opti-build wilsjo2     ...the neural pass before the upscaler, 1-3 passes（神经渲染放在超分之前，1-3 遍）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --opti-build wilsjo2-mfg   ...the same with RTX 40 multi-frame generation (RTX 40 only)（同上并带 RTX 40 多帧生成；仅限 RTX 40）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --opti-build janblade     ...Janblade's fork of wilsjo2's, the same placement（Janblade 基于 wilsjo2 的分支，摆放位置相同）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --opti-build jlrouzies    ...jlrouzies' fork of wilsjo2's, settings applied while the game runs（jlrouzies 基于 wilsjo2 的分支，游戏运行期间即时应用设置）
dlss5-autopilot.exe "D:\Games\Game" --route feeder --feed-helper                 DLSS in the feeder's helper process (64-bit games)（在 feeder 的辅助进程中运行 DLSS；64 位游戏）
dlss5-autopilot.exe "D:\Games\Game" --route optiscaler --own-fg "D:\Downloads\version.dll"   your dlssg_for_sm86 / DLSS Enabler files, D3D12 (after the first time its name: sm86, sm86-winmm, enabler...; experimental)（你的 dlssg_for_sm86 / DLSS Enabler 文件，D3D12；首次之后用名称：sm86、sm86-winmm、enabler……；实验性）
dlss5-autopilot.exe --video ["D:\DLSS5 Player"]     set up the video player（配置视频播放器）
dlss5-autopilot.exe --clip "D:\Games\Game\game.exe" [--seconds 20]   record a before/after clip of the running game（录制运行中游戏的开关对比片段）
dlss5-autopilot.exe --mirror "window title" | "screen 1"           DLSS 5 over another window or a monitor (experimental; --remove takes it out)（在另一个窗口或显示器上运行 DLSS 5；实验性；--remove 移除）
dlss5-autopilot-linux deck install <game> [--scale 20] [--interleave 2] [--fg on|off]   Steam Deck route (experimental)（Steam Deck 路线；实验性）
```

<a id="is-it-safe"></a>

## 是否安全

- **每个发布版本都由 GitHub 构建，而不是个人上传。** 推送版本标签会触发 GitHub 运行器执行 [`release.yml`](.github/workflows/release.yml)，从你可以阅读的提交构建 exe，生成 `SHA256SUMS.txt`，并附带签名的来源证明。用 `certutil -hashfile dlss5-autopilot.exe SHA256` 与发布页核对；用 `gh attestation verify dlss5-autopilot.exe --repo Kizzuwatnaa/DLSS5-Autopilot` 验证证明。
- **或者跳过 exe。** 发布包里的 `dlss5-autopilot.exe` 是 `rust/` 中的 Rust 程序，由 cargo 按已提交的 `Cargo.lock` 构建。同一版本的 Python 源码也可以直接运行：只用标准库和 tkinter，没有 PyPI 依赖（只有分享卡片需要 Pillow）。`git clone` 后运行 `python dlss5_autopilot.py` 即可。
- 它只会写入你安装或更新 DLSS 的游戏文件夹（另外，对 Vulkan 游戏，会写入一个按用户生效的注册表值——写入前会先提示，并在卸载最后一个 Vulkan 游戏时移除；以管理员身份运行时，还会在 Program Files 下为所有用户注册该层的一个副本，且只有以管理员身份再次运行工具才能移除它；在你主动要求时，会写入 `Pictures\DLSS5-Autopilot` / `Videos\DLSS5-Autopilot` 中的截图、片段和分享卡片，带列表备份的 Steam 快捷方式，以及 Sunshine 或 Apollo 应用条目），并把缓存、日志、设置、扫描到的游戏库、封面图片、DLSS 页面上次读取的结果以及 `sightings.json`（已安装游戏的运行进程路径及其加载的 DLL）保存在 `%LOCALAPPDATA%\dlss5-autopilot`。它从不主动要求管理员权限（以管理员身份运行有助于本身以管理员运行的 Vulkan 或 DXVK 游戏；也允许向只有管理员可写的文件夹安装，但正常启动的游戏里的 ReShade 同样无法在那里写入日志或设置）。没有遥测，没有账号。唯一可能发送的是游戏名称，用于 Steam 商店搜索封面，且只有在你同意之后才会发送（见“网络访问”）。
- **网络访问**仅限于：`reshade.me`、`raw.githubusercontent.com`、`api.github.com`、`github.com`、`objects.githubusercontent.com`、`codeload.github.com`。下载地址和版本固定在 [`core/sources.py`](core/sources.py)（exe 中为 [`rust/crates/net/src/sources.rs`](rust/crates/net/src/sources.rs)）；视频播放器、更新检查和共享结果列表的地址在 `core/video.py`、`core/update.py` 和 `core/community.py`。非 Steam 游戏的封面来自 Epic 的图片服务器（Epic 自己的目录缓存为该游戏记录的 https 地址，通常是 `cdn1.epicgames.com`）以及 `store.steampowered.com`、`api.steampowered.com`、`shared.fastly.steamstatic.com`、`cdn.cloudflare.steamstatic.com`（其他所有商店）：商店搜索会发送游戏名称，其他请求只发送应用编号或图片地址。具体 URL 在 [`core/covers.py`](core/covers.py)。在游戏库首次遇到没有封面的游戏并征求你同意之前，这些都不会发生；**视图** → *在线查找封面* 可再次关闭，关闭后显示图标。
- **杀毒软件警告。** Defender 的云端启发式（`Wacatac.B!ml`、`Ulthar.A!ml`——`!ml` 是置信度，不是命中特征）可能会在新版本发布后的头几个小时里将其删除，那时还没有足够多的电脑运行过它；一天之后同一个文件就不会被理会。每个版本发布时都会作为误报提交给微软；如果你遇到了，请在 Windows 安全中心 → 保护历史记录 → 还原 → 允许，或者直接从源码运行。SmartScreen 的 *Windows 已保护你的电脑* 是因为缺少付费证书，不是文件本身有问题：更多信息 → 仍要运行。误报可提交至 <https://www.microsoft.com/en-us/wdsi/filesubmission>。

<a id="code-signing"></a>

## 代码签名政策

免费代码签名由 [SignPath.io](https://signpath.io) 提供，证书由 [SignPath Foundation](https://signpath.org) 签发。签名在 GitHub Actions 的发布工作流中、GitHub 托管的运行器上完成；SignPath 在签名前会确认构建确实出自该工作流，因此已签名的 `dlss5-autopilot.exe` 就是对应标签提交所构建的产物。

- **团队角色。** 作者、审核者与批准者：[Kizzuwatnaa](https://github.com/Kizzuwatnaa)（项目所有者）。其他人的改动在合并前由所有者审核；只有所有者能批准签名请求。
- **隐私政策。** 除非用户明确要求，本程序不会向任何联网系统传输信息。它安装的组件从[网络访问](#is-it-safe)中列出的发布方下载。没有遥测，没有账号。只有在用户回答同意游戏库的询问后（且其 **视图** 菜单中的 *在线查找封面* 保持开启时），才会在线查找封面：没有 Steam、Epic 或 Xbox 封面的游戏名称会被发送到 Steam 的商店搜索。安装的组件属于第三方软件，各自遵循其条款，见下方链接。

<a id="credits-licensing"></a>

## 致谢与许可

本工具是一个下载器和配置器。每个组件都遵循其自身许可，从各自的发布方获取。工具自己的部分——探针插件、高光着色器和窗口镜像——从本仓库构建；Steam Deck NR 运行时是 TheAutomatic 的 DLSSNR-AMD，随附其 LICENSE、NOTICE 和 CREDITS 一起打包。

| 组件 | 项目 | 许可 |
|---|---|---|
| ReShade、着色器头文件 | [crosire/reshade](https://github.com/crosire/reshade) · [reshade-shaders](https://github.com/crosire/reshade-shaders) | BSD-3-Clause · 逐文件 |
| DLSS5-Feeder | [jlrouzies-fr/DLSS5-Feeder](https://github.com/jlrouzies-fr/DLSS5-Feeder) | 见仓库 |
| dlss5-bridge | [NIGos/dlss5-bridge](https://github.com/NIGos/dlss5-bridge) | MIT |
| neural-upstream | [matiasLombo/neural-upstream](https://github.com/matiasLombo/neural-upstream) | MIT |
| standalone-dlssnr | [kibblerz/DLSS5-Reshade-AIO](https://github.com/kibblerz/DLSS5-Reshade-AIO) | Apache-2.0 |
| GITC-Uplift | [ghostinthecamera/GITC-Uplift](https://github.com/ghostinthecamera/GITC-Uplift) | MIT |
| DLSSNR-AMD | [TheAutomatic/DLSSNR-AMD](https://github.com/TheAutomatic/DLSSNR-AMD)（从其发布页下载，从不镜像） | PolyForm Noncommercial 1.0.0 |
| Steam Deck NR 运行时（Linux，仅 deck 路线） | TheAutomatic 的 [DLSSNR-AMD](https://github.com/TheAutomatic/DLSSNR-AMD) 分支 `dlssnr_rdna2_port_evaluation`：RDNA 2 移植由 Haoz 完成，基于 [Matheus Ferreira de Souza](https://github.com/MatheusFerreiraS) 的工作；DLSSNR-AMD 基于 [mochizuki0323 的 DLSSNR-AMD](https://gitlab.com/mochizuki0323/DLSSNR-AMD)（MIT）。随本项目的补丁（`deck-nr/`）打包为 `dlss5-deck-nr-runtime-<version>.zip` | PolyForm Noncommercial 1.0.0 |
| OptiScaler（Steam Deck 路线） | [optiscaler/OptiScaler](https://github.com/optiscaler/OptiScaler) 0.9.5 | GPL-3.0 |
| lsfg-vk、decky-lsfg-vk（Steam Deck 路线；仅检测，从不下载） | PancakeTAS 的 [lsfg-vk](https://github.com/PancakeTAS/lsfg-vk) · [xXJSONDeruloXx/decky-lsfg-vk](https://github.com/xXJSONDeruloXx/decky-lsfg-vk) | CC BY-NC-ND 4.0 · BSD-3-Clause |
| CheekyFoveatedDLSS（foveated 路线；也会在游戏文件夹中被识别） | [ClarkCheekyKent/CheekyFoveatedDLSS](https://github.com/ClarkCheekyKent/CheekyFoveatedDLSS)（v0.7.0，从其发布页下载并用其 SHA-256 校验，从不镜像；其 `licenses/` 文件夹随装） | GPL-3.0 |
| 编译进 dlss5-probe 插件的代码 | ReShade 插件头文件（[crosire/reshade](https://github.com/crosire/reshade)）· [Dear ImGui](https://github.com/ocornut/imgui) · [stb_image_write](https://github.com/nothings/stb) | BSD-3-Clause · MIT · 公共领域 / MIT |
| OptiScaler DLSS-NR 分支 | [Dagherbou/OptiScaler_DLSSNR](https://github.com/Dagherbou/OptiScaler_DLSSNR) | GPL-3.0 |
| OptiScaler 分支，多帧生成 | [y4my4my4m/OptiScaler_DLSSNR_Multipass_MFG](https://github.com/y4my4my4m/OptiScaler_DLSSNR_Multipass_MFG) | GPL-3.0 |
| OptiScaler 分支，超分前的神经渲染 | [wilsjo2/OptiScaler-DLSSNR-PreSR-Multipass](https://github.com/wilsjo2/OptiScaler-DLSSNR-PreSR-Multipass) | GPL-3.0 |
| 基于 wilsjo2 分支的 OptiScaler 分支 | [Janblade/OptiScaler-F5-DLSSNR-Multipass](https://github.com/Janblade/OptiScaler-F5-DLSSNR-Multipass) | GPL-3.0 |
| 基于 wilsjo2 分支的 OptiScaler 分支，即时设置 | [jlrouzies-fr/OptiScaler-DLSSNR-PreSR-Multipass](https://github.com/jlrouzies-fr/OptiScaler-DLSSNR-PreSR-Multipass) | GPL-3.0 |
| LumeniteFX · VORT 着色器 | [umar-afzaal/LumeniteFX](https://github.com/umar-afzaal/LumeniteFX) · [vortigern11/vort_Shaders](https://github.com/vortigern11/vort_Shaders) | AGNYA · MIT |
| DXVK | [doitsujin/dxvk](https://github.com/doitsujin/dxvk) | zlib/libpng |
| REFramework（仅 RE Engine 游戏） | [praydog/REFramework-nightly](https://github.com/praydog/REFramework-nightly) | MIT |
| 支持 DLSS 5 的 Remix 运行时（仅替换选项） | [lunks/dxvk-remix-plus-dlssnr](https://github.com/lunks/dxvk-remix-plus-dlssnr) | 见仓库 |
| RTX40MFG-Unlock、Ultimate ASI Loader（仅多帧生成选项） | [dashdogy/RTX40MFG-Unlock](https://github.com/dashdogy/RTX40MFG-Unlock) · [ThirteenAG/Ultimate-ASI-Loader](https://github.com/ThirteenAG/Ultimate-ASI-Loader) | MIT · MIT |
| MPC-HC、yt-dlp、ffmpeg（仅视频） | 各自的发布页 | GPL / Unlicense / GPL |
| Sunshine、Apollo、Moonlight（串流到 Deck；仅检测，从不下载） | [LizardByte/Sunshine](https://github.com/LizardByte/Sunshine) · [ClassicOldSong/Apollo](https://github.com/ClassicOldSong/Apollo) · [moonlight-stream](https://github.com/moonlight-stream/moonlight-qt) | GPL-3.0 · GPL-3.0 · GPL-3.0 |
| video2dlssnr（渲染视频文件，仅视频） | [DaniilSokolyuk/video2dlssnr](https://github.com/DaniilSokolyuk/video2dlssnr) | MIT |
| RenoDX DLSS 5 插件（Krish、ShortFuse——[renodx](https://github.com/clshortfuse/renodx)） | 社区镜像 [RankFTW/rhi-repo](https://github.com/RankFTW/rhi-repo) | **专有，无公开许可** |
| NVIDIA DLSS 运行时（超分辨率、光线重建、帧生成） | [NVIDIA/DLSS](https://github.com/NVIDIA/DLSS) | NVIDIA DLSS SDK 许可 |
| NVIDIA NGX 神经渲染运行时 | 社区镜像 [RankFTW/rhi-repo](https://github.com/RankFTW/rhi-repo) | **专有，无公开许可** |

DLSS 5 插件和神经渲染运行时是闭源的，没有公开许可。它们不在本仓库中，不在发布压缩包中，也不在这里重新分发；工具只是像普通人一样从公开的社区镜像下载它们。如果你介意这一点，请不要使用本工具。三个 NVIDIA 运行时取自 NVIDIA 自己的仓库，遵循 NVIDIA SDK 许可；镜像中的同款构建保留在列表靠后的位置，手动选择版本时仍可来自镜像。Remix 模组从不镜像。本项目与 NVIDIA、ReShade、RenoDX、OptiScaler、RTX Remix 或上述任何项目均无关联，也未获得其认可。安装器自身代码采用 MIT 许可——见 [LICENSE](LICENSE)；其覆盖与不覆盖的范围见 [NOTICE](NOTICE)。权利方如有异议，请提交 issue，我们会处理。

感谢 [perseval-BLR/dlss5-classic-games](https://github.com/perseval-BLR/dlss5-classic-games) 在 OpenGL 方面的发现。

<details>
<summary>构建、测试与目录结构</summary>

```
build.bat                      需要 Python 3.10+ 和 pyinstaller；正式发布版由 GitHub 构建
cd rust && cargo build --release   Rust 程序（dlss5-autopilot.exe）；正式发布版由 GitHub 构建
python test_all.py             全部测试
python test_install.py         在临时文件夹中端到端安装 + 卸载
python test_clean_machine.py   空缓存、无本地文件
```

```
dlss5_autopilot.py    入口（GUI + CLI）
core/games.py         扫描游戏库         core/emulators.py   模拟器配置
core/library.py       在多次启动之间保存的游戏库
core/pe.py            PE 解析、API 检测、exe 排序
core/gpu.py           显卡、驱动、CUDA 架构、构建档位
core/dlss.py          哪条路线适合游戏和显卡
core/sources.py       所有下载 URL 和版本固定
core/net.py           下载、缓存、解压
core/covers.py        非 Steam 游戏的封面：Epic、Xbox、Steam 商店
core/installer.py     安装引擎、路线切换、卸载
core/optiscaler.py    OptiScaler 路线      core/remix*.py    Remix 路线
core/vulkan.py        ReShade 作为 Vulkan 层  core/dxvk.py      D3D9/D3D11 -> Vulkan
core/refw.py          REFramework               core/anticheat.py 反作弊标记
core/reshade_ini.py   ReShade.ini 和预设      core/feedcfg.py   feeder / bridge 配置
core/diagnose/        日志 -> 结论、bug 报告正文
core/wincrash.py      Windows 自己的应用程序错误记录
core/autotune.py      根据开销推算达到目标帧率所需的工作区域
core/community.py     其他人在这个游戏中的发现
core/autopilot.py     安装、启动游戏、读取加载项、尝试下一条
core/watch.py         哪些进程在运行，以及其中加载了哪些 DLL
core/lookout.py       监视器：已安装游戏的启动与关闭
core/verdicts.py      哪些结论可能被另一条路线改变
core/reportui.py      bug 报告需要回答的两个问题
core/components.py    已安装的组件是否仍是最新？
core/update.py / selfupdate.py    检查更新、校验后替换
core/video.py         MPC-HC、YouTube、离线处理、摄像头
core/probe.py         游戏内探针看到的内容   probe/   探针插件（C++）
core/clip.py          前后对比片段        core/stream.py      Sunshine / Apollo 应用条目
core/amdnr.py         amd 路线（DLSSNR-AMD）
core/benchmark.py     60 秒开/关测试          core/sharecard.py   分享卡片
core/setcode.py       D5- 设置代码            core/drivernote.py  驱动变更后的提示
core/mirror.py        在任意窗口上运行 DLSS 5   mirror/  其辅助程序（C++）
core/i18n.py, lang/   窗口界面语言
rust/                 Rust 程序，逐个 crate；crates/linux 是 Linux 命令行
deck-nr/              Steam Deck NR 运行时包的构建方式
site/doctor/          日志诊断页面
core/ui/              界面：shell（窗口、日志抽屉、对话框）、kit（控件）、
                      library、游戏页面与设置、video、
                      remix、vr、deck 与 captures 页面、托盘图标、
                      游戏封面与配色

_tools/upstream_watch.py     上游有哪些变动，声称修复了什么
_tools/replay_report.py      用 bug 报告自带的日志回放诊断
_tools/gui_scale_check.py    在其他显示缩放下测量窗口
_tools/walkthrough.py        驱动窗口本身走完每条路线
_tools/detect_check.py       游戏库中每个游戏被检测成什么
docs/releases/               每个版本的更新说明，以标签命名
```
</details>
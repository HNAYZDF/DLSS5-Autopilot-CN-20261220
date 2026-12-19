//! dlss5_autopilot.py: the entry point - the command line, and how the
//! window starts.
//!
//! `main(argv, core, out, start_window)` is the whole entry: the CLI's
//! parsing and dispatch, and with no command the `start_window` callback
//! (the egui layer passes the real window in; its return is the exit code).
//! Every machine call goes through `AppCore` (`Real` is the ported crates);
//! output goes through `Out` (stdout, stderr, and attaching to the calling
//! terminal - the exe is built without a console of its own).

#![allow(clippy::result_large_err)] // PyErr is a whole Python exception: class, text, chain

use dlss5_core::py::err::{PyErr, PyResult};
use dlss5_core::py::json::{self as pj, J};
use dlss5_core::py::{self as py, path as pp};
use dlss5_dlss::{self as dlss, community};
use dlss5_games::Game;
use dlss5_installbase::Options;

pub const VERSION: &str = dlss5_update::VERSION;

/// The module docstring --help prints.
pub const DOC: &str = r#"DLSS 5 Autopilot - 入口程序。

界面模式：      dlss5-autopilot.exe
命令行用法：    dlss5-autopilot.exe "D:\Games\Game" [--check | --remove]
                                                    [--route native|upstream|optiscaler|renodx|bridge|feeder|standalone|uplift|remix|amd|foveated]
                                                    [--dxvk | --no-dxvk] [--remix-swap] [--vr]
                                                    [--no-gpu-pref]
                                                    [--opti-build y4my4my4m|wilsjo2|wilsjo2-mfg|janblade|jlrouzies]
                                                    [--feed-helper]
                                                    [--own-fg "D:\Downloads\version.dll" | sm86 | enabler]
                                                    [--vr-headset | --no-vr-headset] [--fps-cap 60]
                                                    [--highlight-protect | --no-highlight-protect]
                                                    [--own dlssnr|optiscaler|reshade|feeder="D:\Downloads\file"]
                dlss5-autopilot.exe --video ["D:\DLSS5 Player"]  视频播放器
                dlss5-autopilot.exe --mirror "窗口标题" | "屏幕 1"  （实验性）
                dlss5-autopilot.exe --clip "D:\Games\Game\game.exe" [--seconds 20]
                dlss5-autopilot.exe --self-check  本版本自带的内容

--clip 会把正在运行的游戏的前后对比 MP4 录到
Videos\DLSS5-Autopilot：DLSS 5 开、关、再开，带标注，方法是按两下
ReShade 的效果开关热键（默认 Scroll Lock，改动过则为你设置的热键）。

--mirror（实验性）通过一个可鼠标穿透的副本，在其旁侧安装 feeder 路线，
把 DLSS 5 叠加到另一个窗口或整块显示器（"屏幕 1"）上。
它与被显示的窗口共用显卡，因此有游戏在运行时会拒绝启动。
Ctrl+Alt+Shift+M 可关闭它；--mirror --remove 会再次卸载它的安装。

--route amd 让 DLSS 5 的神经渲染网络通过 TheAutomatic 的 DLSSNR-AMD
在 AMD Radeon 显卡上以 Vulkan 运行 - 不使用 NVIDIA 的运行时。
带 DLSS、FSR 或 XeSS 选项的 64 位游戏会以 OptiScaler 插件的方式获得它
（End 键打开 NR Control）；其他 DirectX 10/11/12 游戏则通过 ReShade 获得。
RDNA4（RX 9000）是它的主要目标；RDNA3 和 RDNA3.5 上属于实验性。

--route foveated 安装 ClarkCheekyKent 的 CheekyFoveatedDLSS：
在画面中心以全开销运行游戏自带的 DLSS，边缘则用更低开销，
适合超宽屏和 VR，神经渲染环节位置不变（F8 打开它的菜单）。
需要已经使用 DLSS（超分）的 64 位 DirectX 11/12 或 Vulkan 游戏；
按作者所述，带 DLSS 的 VR 游戏用法相同。它的 OpenXR 图层有单独的
安装程序，本工具不会运行它。不使用 ReShade。

--dxvk 通过 DXVK 让 D3D11 游戏运行在 Vulkan 上，ReShade 作为 Vulkan
图层加载，而不再作为游戏目录里的 DLL。已知需要它的游戏（合金装备 V）
默认启用；--no-dxvk 可关闭。

--remix-swap 仅用于 --route remix：当游戏的 RTX Remix 模组自带的运行时
不含 DLSS 5 神经渲染环节时，替换为带该环节的社区版本。
属于实验性 - 它同时会替换掉模组自带运行时里针对特定游戏的修复。

--vr 还会注册 ReShade 的 OpenXR 图层，用于通过 OpenXR 绘制的游戏。
桌面窗口只是一个镜像，所以仅仅放一个代理 DLL 不会让头显里有任何变化；
OpenVR/SteamVR 游戏无论哪种方式都不受影响。该注册按用户生效而非按游戏，
最后一次 VR 卸载时会将它移除。

--no-gpu-pref 不改动 Windows 的图形设置。默认情况下，当机器上既有
NVIDIA 显卡又有另一块 GPU（笔记本）时，游戏以及 feeder 的辅助进程
会被设为高性能，以便在 NVIDIA 显卡上绘制；已有的选择会被保留，
--remove 会将其撤掉。

--opti-build 仅适用于 --route optiscaler，用于选择 Dagherbou 之外的
分支：y4my4my4m（多通道、多帧生成）、
wilsjo2（神经渲染环节位于超分器之前 - 安装时开启该放置方式，
该分支自身默认是关闭的），或
wilsjo2-mfg（同上，来自该分支的 RTX 40 多帧生成包；已知不是 RTX 40
的显卡上会被拒绝），或 janblade（wilsjo2 的分支，放置方式相同），
或 jlrouzies（wilsjo2 的分支，游戏运行时把神经渲染设置写入
OptiScaler.ini 生效）。

--feed-helper 用于 64 位游戏上的 --route feeder：DLSS 改为运行在
host64\dlss5-feed-host64.exe 中，而不是游戏自身进程内，适用于游戏
进程无法启动它的情形（feeder 1.18.0 及以上）。

--own-fg 仅适用于 D3D12 游戏上的 --route optiscaler：使用你自己下载的
帧生成文件 - dlssg_for_sm86（它的 version.dll，旁边配有 dlssg_sm86.ini，
或 alternatives\ 里的某个代理并把 ini 复制到旁边）或 DLSS Enabler
（它的 version.dll）。首次使用时给出该 dll 的路径；工具会保留一份副本，
之后只需给名称：sm86、sm86-winmm、sm86-dxgi、sm86-d3d12、sm86-dbghelp
或 enabler。属于实验性，--remove 时会一并移除。

--vr-headset 与 --vr 一起用于 ReShade 路线上的 64 位游戏：
ReShade 仅以 OpenXR 图层方式安装，游戏旁不会出现代理 DLL。尚未测试。

--fps-cap 仅适用于 --route optiscaler：OptiScaler 会把游戏限制在该帧率
（1-1000）；0 表示取消限制。

--highlight-protect 仅适用于 --route feeder 和 bridge：在神经渲染环节之后
应用一个着色器，避免明亮的天空、灯光和火焰被它压平。

重新安装时会沿用上次安装的头显模式、帧率上限和高光保护，
除非给出了对应的开关。

--own 可用你自己下载的文件替代某一项的下载：
--own dlssnr="D:\Downloads\nvngx_dlssnr.dll"。类型包括
dlssnr、optiscaler（其 .zip 或 .7z）、reshade（ReShade64.dll 或
ReShade32.dll）和 feeder（其 .addon64 或 .addon32）；每给一项就写一次
--own。写入任何内容之前，每个文件都会先与游戏、路线和显卡进行校验。

--self-check 会报告本版本是否自带翻译、高光着色器、探针插件和
镜像辅助程序；缺少任一项时退出码为 1。
"#;

/// stdout, stderr and the console.
pub trait Out {
    /// _console(): attach to the calling terminal (the exe has no console)
    fn console(&mut self);
    fn out(&mut self, s: &str);
    fn err(&mut self, s: &str);
}

/// What dlss.detect answers, as far as the command line reads it.
#[derive(Clone, Debug, Default)]
pub struct Support {
    pub recommended: String,
    pub options: Vec<String>,
    pub native_dlss: bool,
    pub upscaler: String,
    pub reason: String,
    pub evidence: Vec<String>,
    pub upscaler_evidence: Vec<String>,
}

/// What install() reports back to the command line.
#[derive(Clone, Debug, Default)]
pub struct Installed {
    pub written: usize,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

/// Every machine call the command line makes.
pub trait AppCore {
    fn games_manual(&self, target: &str) -> PyResult<Game>;
    fn wants_dxvk(&self, g: &Game) -> PyResult<Option<String>>;
    fn gpu_detect(&self) -> PyResult<(Option<String>, Option<i64>)>;
    fn driver_version(&self) -> PyResult<Option<String>>;
    fn community_cached(&self) -> PyResult<J>;
    fn dlss_detect(&self, g: &Game, sm: Option<i64>, driver: Option<&str>, shared: &J) -> PyResult<Support>;
    fn reliability(&self, g: &Game, route: &str) -> PyResult<(String, String)>;
    fn other_vendor(&self) -> PyResult<Option<String>>;
    fn check_supported(&self, g: &Game) -> PyResult<(bool, String)>;
    fn no_dlss_here(&self) -> PyResult<Option<String>>;
    fn own_fg_refusal(&self, root: &str, opt: &Options) -> PyResult<String>;
    fn launcher_warning(&self, g: &Game) -> PyResult<String>;
    /// prefs.find_renodx()'s local file, when there is one
    fn find_renodx(&self) -> PyResult<Option<String>>;
    fn plan(&self, g: &Game, opt: &Options) -> PyResult<Vec<String>>;
    fn mfg_warnings(&self, g: &Game, opt: &Options, root: &str) -> PyResult<Vec<String>>;
    fn gpu_pref_line(&self, root: &str, g: &Game, opt: &Options) -> PyResult<String>;
    fn overlay_key_name(&self, default: &str) -> PyResult<String>;
    fn ownfg_stored(&self, key: &str) -> PyResult<bool>;
    /// (key, files) for the dll the person gave
    fn ownfg_identify(&self, path: &str) -> PyResult<(String, Vec<(String, String)>)>;
    fn ownfg_store(&self, key: &str, files: &[(String, String)]) -> PyResult<()>;
    fn vulkan_games_or_none(&self) -> PyResult<J>;
    fn vulkan_cleanup_machine(&self, vulkan_games: &J) -> PyResult<bool>;
    fn uninstall(&self, g: &Game, log: &mut dyn FnMut(&str)) -> PyResult<()>;
    fn install(&self, g: &Game, opt: &mut Options, log: &mut dyn FnMut(&str), prog: &mut dyn FnMut(i64, &str))
               -> PyResult<Installed>;
    fn video_default_dir(&self) -> PyResult<String>;
    fn video_prepare(&self, folder: &str, log: &mut dyn FnMut(&str), prog: &mut dyn FnMut(i64, &str))
                     -> PyResult<Game>;
    fn mirror_default_dir(&self) -> PyResult<String>;
    fn mirror_targets(&self) -> PyResult<Vec<String>>;
    fn mirror_prepare(&self, folder: &str, log: &mut dyn FnMut(&str)) -> PyResult<Game>;
    fn mirror_ready(&self, folder: &str) -> PyResult<bool>;
    fn mirror_start(&self, folder: &str, target: &str) -> PyResult<()>;
    /// installer.options_from_manifest(): the last install's settings
    fn options_from_manifest(&self, root: &str) -> PyResult<Option<Options>>;
    /// installer.preview(g, opt).blockers
    fn preview_blockers(&self, g: &Game, opt: &Options) -> PyResult<Vec<String>>;
    /// clip.record(target, seconds): the MP4's path
    fn clip_record(&self, target: &str, seconds: f64, log: &mut dyn FnMut(&str)) -> PyResult<String>;
    /// (name, what, present) for each file the exe must carry
    fn self_check_rows(&self) -> PyResult<Vec<(String, String, bool)>>;
    /// installer.own_file_problem(kind, path, g, opt)
    fn own_file_problem(&self, kind: &str, path: &str, g: &Game, opt: &Options) -> PyResult<String>;
}

fn label_of(route: &str) -> PyResult<&'static str> {
    dlss::LABELS
        .iter()
        .find(|(k, _)| *k == route)
        .map(|(_, v)| *v)
        .ok_or_else(|| PyErr::new("KeyError", py::repr::repr_str(route)))
}

fn upscaler_name(k: &str) -> PyResult<&'static str> {
    dlss::UPSCALER_NAMES
        .iter()
        .find(|(a, _)| *a == k)
        .map(|(_, v)| *v)
        .ok_or_else(|| PyErr::new("KeyError", py::repr::repr_str(k)))
}

/// f"{s:<n}"
fn ljust(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(n - len))
    }
}

fn prog_line(p: i64, m: &str) -> String {
    format!("\r  {p:>3}%  {}", ljust(m, 60))
}

fn api_s(g: &Game) -> Option<String> {
    g.api.as_str().map(String::from)
}

/// The command line's options, as `main` parsed them.
#[derive(Clone, Debug, Default)]
pub struct Cli {
    pub remove: bool,
    pub check: bool,
    pub route: String,
    pub dxvk: Option<bool>,
    pub remix_swap: bool,
    pub vr: bool,
    pub opti_build: String,
    pub gpu_pref: bool,
    pub own_fg: String,
    pub feed_helper: bool,
    pub vr_headset: Option<bool>,
    pub fps_cap: Option<i64>,
    pub highlight_protect: Option<bool>,
    /// --own kind=path, in the order given (a kind given twice: the last)
    pub own_files: Vec<(String, String)>,
}

/// Headset mode, frame cap and highlight protect for this run: the flag
/// when one was given, else the last install's record - a command-line
/// reinstall used to drop what the window had set. Each only where it
/// applies. Returns (vr_headset, fps_cap, highlight_protect, strength,
/// threshold) and the lines to print.
pub fn settings(route: &str, vr: bool, prev: Option<&Options>, a: &Cli) -> ((bool, i64, bool, i64, i64), Vec<String>) {
    let hs = a.vr_headset.unwrap_or_else(|| prev.map(|p| p.vr_headset).unwrap_or(false));
    let cap = a.fps_cap.unwrap_or_else(|| prev.map(|p| p.fps_cap).unwrap_or(0));
    let hp = a.highlight_protect.unwrap_or_else(|| prev.map(|p| p.highlight_protect).unwrap_or(false));
    let applies_hs = vr && ![dlss::OPTI, dlss::REMIX, dlss::AMD].contains(&route);
    let applies_cap = route == dlss::OPTI;
    let applies_hp = dlss5_installer::HP_ROUTES.contains(&route);
    let mut lines = Vec::new();
    if a.vr_headset == Some(true) && !applies_hs {
        lines.push("提示    : --vr-headset 仅在 ReShade 路线配合 --vr 时生效；此处已忽略".to_string());
    }
    if a.fps_cap.unwrap_or(0) != 0 && !applies_cap {
        lines.push("提示    : --fps-cap 仅适用于 --route optiscaler；此处已忽略".to_string());
    }
    if a.highlight_protect == Some(true) && !applies_hp {
        lines.push("提示    : --highlight-protect 仅适用于 --route feeder 和 bridge；此处已忽略".to_string());
    }
    let (hs, cap, hp) = (hs && applies_hs, if applies_cap { cap } else { 0 }, hp && applies_hp);
    let mut kept = Vec::new();
    if hs && a.vr_headset.is_none() {
        kept.push("VR 头显模式".to_string());
    }
    if cap != 0 && a.fps_cap.is_none() {
        kept.push(format!("帧率上限 {cap} fps"));
    }
    if hp && a.highlight_protect.is_none() {
        kept.push("高光保护".to_string());
    }
    if !kept.is_empty() {
        lines.push(format!("沿用    : {}（来自上次安装）", kept.join(", ")));
    }
    let dial = |f: fn(&Options) -> i64| if hp { prev.map(f).unwrap_or(-1) } else { -1 };
    ((hs, cap, hp, dial(|p| p.highlight_strength), dial(|p| p.highlight_threshold)), lines)
}

pub fn cli(c: &dyn AppCore, out: &mut dyn Out, target: &str, a: &Cli, game: Option<Game>) -> PyResult<i32> {
    let p = |out: &mut dyn Out, s: &str| out.out(&format!("{s}\n"));
    let g = match game {
        Some(g) => g,
        None => c.games_manual(target)?,
    };
    if g.exe.is_none() {
        out.err(&format!("错误：在 {target} 中找不到可执行文件\n"));
        return Ok(1);
    }
    let need = c.wants_dxvk(&g)?;
    let use_dxvk = a.dxvk.unwrap_or(need.as_deref().map(|n| !n.is_empty()).unwrap_or(false));
    let (card, sm) = c.gpu_detect()?;
    let driver = c.driver_version()?;
    let shared = c.community_cached()?;
    let mut sup = c.dlss_detect(&g, sm, driver.as_deref(), &shared)?;
    let (mut level, mut why_rel) = c.reliability(&g, &sup.recommended)?;
    p(out, &format!("游戏    : {}", g.name.py_str()));
    if let Some(card) = card.as_deref().filter(|c| !c.is_empty()) {
        let drv = c.driver_version()?;
        let tail = match drv.as_deref() {
            Some(d) if !d.is_empty() => format!("  驱动 {d}"),
            _ => String::new(),
        };
        p(out, &format!("显卡    : {card} ({}){tail}", dlss5_gpu::label(sm)));
        // ...the warning itself is printed after --route has had its say,
        // a few lines below: it depends on which route is actually used.
    } else {
        let vendor = c.other_vendor()?;
        if vendor.as_deref() == Some("AMD") {
            p(out, "显卡    : 未检测到 NVIDIA 显卡");
            for line in py::splitlines(dlss5_gpu::AMD_ANSWER) {
                p(out, &format!("          {}", py::strip(line)));
            }
        } else {
            p(out, "显卡    : 未检测到 NVIDIA 显卡 - DLSS 5 无法运行");
        }
    }
    let has_card = card.as_deref().map(|c| !c.is_empty()).unwrap_or(false);
    let exe = g.exe.clone().unwrap_or_default();
    p(out, &format!("程序    : {exe}"));
    p(out, &format!("架构    : {}   接口：{} ({})", g.bit_label(), pj::py_str(&g.api), pj::py_str(&g.api_why)));
    if !a.route.is_empty() {
        if !sup.options.contains(&a.route) {
            out.err(&format!(
                "错误：路线“{}”不适用于此游戏（可选：{}）\n",
                a.route,
                sup.options.join(", ")
            ));
            return Ok(1);
        }
        sup.recommended = a.route.clone();
        // An explicit --route is the answer; the reason and the outlook
        // belong to the recommendation it just overrode - printing either
        // would describe a route this run is not taking.
        sup.reason = String::new();
        (level, why_rel) = c.reliability(&g, &sup.recommended)?;
    }
    if has_card {
        // The same warning the install page shows, for the route that will
        // actually be installed. A command-line install on a driver that
        // cannot run any of this used to proceed in silence.
        let drv = c.driver_version()?;
        if let Some(w) = dlss::driver_warning(&sup.recommended, drv.as_deref(), Some(&sup.options)) {
            if !w.is_empty() {
                p(out, &format!("驱动    : {w}"));
            }
        }
        let cached = c.community_cached()?;
        let drv = c.driver_version()?.unwrap_or_default();
        let said = community::driver_note(&cached, &drv, &sup.recommended)?;
        if !said.is_empty() {
            p(out, &format!("共享    : {said}"));
        }
    }
    p(out, &format!("路线    : {}", label_of(&sup.recommended)?));
    for o in &sup.options {
        let (usable, note) = dlss::fit(o, api_s(&g).as_deref(), sup.native_dlss, sm, &sup.upscaler);
        p(out, &format!(
            "          {} {}{}{note}",
            if *o == sup.recommended { "*" } else { " " },
            ljust(o, 11),
            if usable { "" } else { "此电脑不可用 - " }
        ));
    }
    if sup.native_dlss {
        p(out, &format!("          此游戏自带 DLSS（{}）", sup.evidence.iter().take(3).cloned().collect::<Vec<_>>().join(", ")));
    } else if !sup.upscaler.is_empty() {
        p(out, &format!(
            "          此游戏自带 {}，但不含 DLSS（{}）",
            upscaler_name(&sup.upscaler)?,
            sup.upscaler_evidence.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    if !sup.reason.is_empty() {
        p(out, &format!("          {}", sup.reason));
    }
    p(out, &format!("前景    : {level} - {why_rel}"));
    if use_dxvk {
        let n = match need.as_deref() {
            Some(n) if !n.is_empty() => format!("（{n} 被 ReShade 挂钩时会自行关闭）；"),
            _ => String::new(),
        };
        p(out, &format!(
            "dxvk    : 启用 - {n}游戏将改为通过 Vulkan 渲染，ReShade 以 Vulkan 图层方式加载（加 --no-dxvk 可关闭）"
        ));
    }
    let mut own_fg = a.own_fg.clone();
    if !own_fg.is_empty() && sup.recommended != dlss::OPTI {
        p(out, "提示    : --own-fg 仅适用于 --route optiscaler；此处已忽略");
        own_fg.clear();
    } else if !own_fg.is_empty() && api_s(&g).as_deref() != Some("DX12") {
        // the window shows the row on D3D12 games only: DLSS frame
        // generation is D3D12 (gate 2.0.7)
        p(out, &format!("提示    : --own-fg 仅适用于 D3D12 游戏（当前为 {}）；已忽略", pj::py_str(&g.api)));
        own_fg.clear();
    } else if !own_fg.is_empty() {
        p(out, &format!(
            "帧生成  : {} - {}（{}）",
            dlss5_ownfg::label(&own_fg),
            dlss5_ownfg::dests(&own_fg).join(", "),
            dlss5_ownfg::UNTRIED
        ));
    }
    let root = g.install_dir();
    let prev = c.options_from_manifest(&root)?;
    let ((hs, cap, hp, hp_s, hp_t), lines) = settings(&sup.recommended, a.vr, prev.as_ref(), a);
    for l in &lines {
        p(out, l);
    }
    let mut popt = Options {
        path: sup.recommended.clone(),
        native_dlss: sup.native_dlss,
        dxvk: use_dxvk,
        vr: a.vr,
        opti_build: a.opti_build.clone(),
        upscaler: sup.upscaler.clone(),
        remix_swap: a.remix_swap,
        gpu_pref: a.gpu_pref,
        own_fg: own_fg.clone(),
        feed_helper: a.feed_helper,
        vr_headset: hs,
        fps_cap: cap,
        highlight_protect: hp,
        highlight_strength: hp_s,
        highlight_threshold: hp_t,
        ..Default::default()
    };
    let mut own = pj::Dict::new();
    for (k, v) in &a.own_files {
        own.set(J::s(k), J::s(v));
    }
    popt.own_files = J::Dict(own);
    // --own: each file checked as the window checks it, before anything is
    // written (a wrong kind, a missing file, the wrong architecture or card)
    // dict order: a kind's first position, its last value
    let mut order: Vec<&str> = Vec::new();
    for (k, _) in &a.own_files {
        if !order.contains(&k.as_str()) {
            order.push(k);
        }
    }
    for k in order {
        let v = a.own_files.iter().rev().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default();
        let why = c.own_file_problem(k, &v, &g, &popt)?;
        if !why.is_empty() {
            out.err(&format!("错误：--own {k}：{why}\n"));
            return Ok(2);
        }
    }
    let (ok, why) = c.check_supported(&g)?;
    if a.check {
        // The RTX 40 MFG package on another card is refused by install()
        // before a file is written; --check said "ready" over it (gate
        // 2.0.5). The same check, the same words.
        let smv = sm.map(|x| serde_json::json!(x)).unwrap_or(serde_json::Value::Null);
        let mut refused =
            if ok && sup.recommended == dlss::OPTI { dlss5_optiscaler::card_refusal(&a.opti_build, &smv) } else { String::new() };
        if ok && refused.is_empty() {
            // the card no route runs on (#770), refused by install() too
            refused = c.no_dlss_here()?.unwrap_or_default();
        }
        if ok && refused.is_empty() && !own_fg.is_empty() {
            let o = Options { path: sup.recommended.clone(), own_fg: own_fg.clone(), ..Default::default() };
            refused = c.own_fg_refusal(&root, &o)?;
        }
        // ...and everything else install() refuses before the first write
        // (an old Radeon, CheekyFoveatedDLSS's files, a mod manager's
        // folder, DLSS 5 built in, the game running): --check said "ready"
        // over all of them.
        let blockers = if ok && refused.is_empty() { c.preview_blockers(&g, &popt)? } else { Vec::new() };
        p(out, &format!("已安装  : {}", if g.installed().unwrap_or(false) { "是" } else { "否" }));
        let status = if !refused.is_empty() {
            refused.clone()
        } else if !ok {
            why.clone()
        } else if let Some(b) = blockers.first() {
            b.clone()
        } else {
            "就绪".into()
        };
        p(out, &format!("状态    : {status}"));
        for b in blockers.iter().skip(1) {
            p(out, &format!("受阻    : {b}"));
        }
        // The one mode whose whole job is "look, write nothing" was the one
        // that never said the executable is a launcher.
        let launcher = c.launcher_warning(&g)?;
        if !launcher.is_empty() {
            p(out, &format!("警告    : {launcher}"));
        }
        let local = c.find_renodx()?;
        p(out, &format!(
            "renodx  ：{}",
            local.map(|l| pp::name(&l)).unwrap_or_else(|| "将从镜像下载".into())
        ));
        if ok {
            p(out, &format!("计划    : {}", c.plan(&g, &popt)?.join(" -> ")));
            // ...and what the MFG package needs from the game, which only
            // the finished install used to say.
            for w in c.mfg_warnings(&g, &popt, &root)? {
                p(out, &format!("警告    : {w}"));
            }
            if popt.opti_build == dlss5_optiscaler::PRESR_MFG && popt.fg && api_s(&g).as_deref() == Some("DX12") {
                p(out, &format!("警告    : {}", dlss5_installer::MFG_FSR_FG));
            }
            let gp = c.gpu_pref_line(&root, &g, &popt)?;
            if !gp.is_empty() {
                p(out, &format!("额外    : {gp}（加 --no-gpu-pref 可跳过）"));
            }
        }
        // an unsupported game is not ready either: a script read
        // "status: <why>" with exit code 0 as fine
        return Ok(if refused.is_empty() && blockers.is_empty() && ok { 0 } else { 1 });
    }
    if !ok {
        out.err(&format!("错误：{why}\n"));
        return Ok(1);
    }
    if a.remove {
        c.uninstall(&g, &mut |t| out.out(&format!("{t}\n")))?;
        return Ok(0);
    }
    let rep = {
        let out_cell = std::cell::RefCell::new(&mut *out);
        let r = c.install(
            &g,
            &mut popt,
            &mut |t| out_cell.borrow_mut().out(&format!("{t}\n")),
            &mut |pc, m| out_cell.borrow_mut().out(&prog_line(pc, m)),
        );
        match r {
            Ok(rep) => rep,
            Err(e) if e.cls == "InstallError" => {
                out_cell.borrow_mut().err(&format!("\n错误：{}\n", e.msg));
                return Ok(1);
            }
            Err(e) => return Err(e),
        }
    };
    let warns: Vec<J> = rep.warnings.iter().map(|w| J::s(w)).collect();
    if dlss5_installer::record_lost(&warns) {
        p(out, &format!("\n\n已安装，但未能保存安装记录 - 共写入 {} 个文件。", rep.written));
    } else {
        p(out, &format!("\n\n完成 - 共写入 {} 个文件。", rep.written));
    }
    for w in &rep.warnings {
        p(out, &format!("  ! {w}"));
    }
    // The remix route has no ReShade overlay at all - its settings live in
    // the Remix menu, so the usual advice would send people to a key that
    // does nothing there.
    if sup.recommended == dlss::REMIX || a.route == dlss::REMIX {
        p(out, "游戏内操作：按 Alt+X，打开“Developer Settings Menu”，进入 Post-Processing 标签页，勾选“Enable Neural Uplift (DLSS-NR)”。");
    } else if sup.recommended == dlss::FOVEATED {
        // no ReShade on this route; CheekyFoveatedDLSS has its own menu
        p(out, "游戏内操作：在游戏自身的设置里开启 DLSS - CheekyFoveatedDLSS 直接作用于游戏自带的 DLSS。按 F8 打开它的菜单，在那里做的改动会由它保存。");
    } else if sup.recommended == dlss::AMD {
        // DLSSNR-AMD has no DLSS 5 panel: its keys and settings depend on how
        // it went in (OptiScaler plugin or ReShade), which install() says
        for n in &rep.notes {
            p(out, &format!("  {n}"));
        }
    } else if a.route == dlss::UPLIFT {
        p(out, &format!(
            "游戏内操作：按 {}，打开 GITC Uplift 标签页并勾选 Enable - 它初始是关闭的。标签页顶部的卡片会显示它是否在正常工作。",
            c.overlay_key_name("Home")?
        ));
    } else if sup.recommended == dlss::FEEDER && pj::py_eq(&g.bitness, &J::Int(dlss5_core::py::int::PyInt::from_i64(32))) {
        // the DLSS 5 page is in the game's own overlay and drives the 64-bit
        // helper; the helper's separate window must NOT be alt-tabbed to
        p(out, &format!(
            "游戏内操作：按 {}，然后在 DLSS 5 页面开启神经渲染（F6 可切换）- 它会替你驱动 64 位辅助程序。请使用无边框或独占全屏，并以显示器的原生分辨率游玩：在带边框的窗口里游戏呈现的画面会少几个像素，结果永远无法落到屏幕上。游玩时切勿 Alt+Tab 切换到辅助程序的窗口。请关闭游戏自带的 MSAA/SSAA。",
            c.overlay_key_name("Home")?
        ));
    } else {
        // The route's own key, not ReShade's: OptiScaler opens on Insert.
        let dflt = if sup.recommended == dlss::OPTI { dlss5_optiscaler::OVERLAY_KEY } else { "Home" };
        p(out, &format!(
            "游戏内操作：按 {}，然后在 DLSS 5 面板中启用神经渲染。请关闭游戏自带的 MSAA/SSAA。",
            c.overlay_key_name(dflt)?
        ));
    }
    Ok(0)
}

/// args.remove(x): the first element equal to x.
/// FIXED (app-args): the value after `flag`, taken out by its position.
/// core/ removed the first argument EQUAL to it (the game's path when the
/// two were the same text) and ignored a flag given last. None: no flag;
/// Some(None): the flag is the last argument.
fn take_value(args: &mut Vec<String>, flag: &str) -> Option<Option<String>> {
    let i = args.iter().position(|a| a == flag)?;
    if i + 1 >= args.len() {
        return Some(None);
    }
    Some(Some(args.remove(i + 1)))
}


/// The entry: argv without the program name.
pub fn main(argv: &[String], c: &dyn AppCore, out: &mut dyn Out, start_window: &mut dyn FnMut() -> PyResult<i32>)
            -> PyResult<i32> {
    let mut args: Vec<String> = argv.to_vec();
    let has = |args: &[String], f: &str| args.iter().any(|a| a == f);
    // --remove as administrator with no Vulkan install left also takes off
    // the all-users Vulkan layer an earlier uninstall could not - the
    // clean-up the window does at start. Only on --remove: --check looks
    // and writes nothing.
    if has(&args, "--remove") {
        if let Ok(true) = c.vulkan_games_or_none().and_then(|v| c.vulkan_cleanup_machine(&v)) {
            out.console();
            out.out("已移除：从所有用户列表中清除了我们的 ReShade Vulkan 图层（已无残留的 Vulkan 安装）\n");
        }
    }
    let mut route = String::new();
    match take_value(&mut args, "--route") {
        Some(Some(r)) => route = r,
        Some(None) => {
            out.console();
            out.err("错误：--route 需要一个路线名称\n");
            return Ok(2);
        }
        None => {}
    }
    let mut opti_build = String::new();
    if let Some(b) = take_value(&mut args, "--opti-build") {
        out.console(); // the exe has no console of its own; errors below need one
        let b = b.unwrap_or_else(|| "\0".into()); // given last: no build is named that
        if !dlss5_optiscaler::BUILDS.iter().any(|(k, _)| *k == b) {
            let keys: Vec<&str> = dlss5_optiscaler::BUILDS.iter().map(|(k, _)| *k).filter(|k| !k.is_empty()).collect();
            out.err(&format!("错误：--opti-build 只能取以下值之一：{}\n", keys.join(", ")));
            return Ok(2);
        }
        if !route.is_empty() && route != "optiscaler" {
            out.err("提示：--opti-build 仅适用于 --route optiscaler；此处已忽略\n");
        }
        opti_build = b;
    }
    let mut own_fg = String::new();
    if has(&args, "--own-fg") {
        out.console();
        let Some(Some(mut picked)) = take_value(&mut args, "--own-fg") else {
            out.err("错误：--own-fg 需要你下载的 .dll 路径，或之前用过的名称\n");
            return Ok(2);
        };
        let recipes: Vec<&str> = dlss5_ownfg::recipes().iter().map(|r| r.key.as_str()).collect();
        // a set's name in any case (SM86); anything else is a path
        if recipes.contains(&py::lower(&picked).as_str()) {
            picked = py::lower(&picked);
        }
        let r = (|| -> PyResult<String> {
            if recipes.contains(&picked.as_str()) {
                if !c.ownfg_stored(&picked)? {
                    let label = dlss5_ownfg::label(&picked);
                    return Err(PyErr::new(
                        "OwnFgError",
                        format!(
                            "尚未缓存 {} 的副本 - 请提供你下载的 .dll 路径",
                            label.split(" (").next().unwrap_or("")
                        ),
                    ));
                }
                Ok(picked.clone())
            } else {
                let (key, files) = c.ownfg_identify(&py::norm(&picked).to_string_lossy())?;
                c.ownfg_store(&key, &files)?;
                Ok(key)
            }
        })();
        match r {
            Ok(k) => own_fg = k,
            Err(e) if e.cls == "OwnFgError" || e.isa("OSError") => {
                out.err(&format!("错误：--own-fg：{}\n", e.msg));
                return Ok(2);
            }
            Err(e) => return Err(e),
        }
    }
    let mut own_files: Vec<(String, String)> = Vec::new();
    while let Some(i) = args.iter().position(|a| a == "--own") {
        out.console();
        let v = args.get(i + 1).cloned().unwrap_or_default();
        let (kind, path) = v.split_once('=').unwrap_or(("", ""));
        if kind.is_empty() || path.is_empty() {
            out.err(&format!("错误：--own 的参数格式为 类型=路径，类型可为：{}\n", dlss5_installer::OWN_KINDS.join(", ")));
            return Ok(2);
        }
        own_files.push((kind.to_string(), path.to_string()));
        args.drain(i..i + 2);
    }
    let mut fps_cap = None;
    if has(&args, "--fps-cap") {
        out.console();
        let v = take_value(&mut args, "--fps-cap").flatten().unwrap_or_default();
        let max = dlss5_installer::FPS_CAP_MAX;
        let n = if (1..=4).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit()) { v.parse::<i64>().ok() } else { None };
        match n {
            Some(n) if n <= max => fps_cap = Some(n),
            _ => {
                out.err(&format!("错误：--fps-cap 需要每秒帧数（1-{max}），0 表示不限制\n"));
                return Ok(2);
            }
        }
    }
    if has(&args, "--clip") {
        out.console();
        let mut seconds = dlss5_clip::DEFAULT_SECONDS;
        if let Some(i) = args.iter().position(|a| a == "--seconds") {
            match args.get(i + 1).map(|v| py::ops::float_str(v)) {
                Some(Ok(s)) => {
                    seconds = s;
                    args.drain(i..i + 2);
                }
                _ => {
                    out.err("错误：--seconds 需要一个数字\n");
                    return Ok(2);
                }
            }
        }
        let i = args.iter().position(|a| a == "--clip").unwrap_or(0);
        let Some(target) = args.get(i + 1).filter(|a| !a.starts_with('-')).cloned() else {
            out.err("错误：--clip 需要游戏的 exe 或文件夹\n");
            return Ok(2);
        };
        let r = {
            let cell = std::cell::RefCell::new(&mut *out);
            c.clip_record(&py::norm(&target).to_string_lossy(), seconds, &mut |t| cell.borrow_mut().out(&format!("{t}\n")))
        };
        return match r {
            Ok(_) => Ok(0),
            Err(e) if e.cls == "ClipError" || e.cls == "ValueError" || e.isa("OSError") => {
                out.err(&format!("错误：{}\n", e.msg));
                Ok(1)
            }
            Err(e) => Err(e),
        };
    }
    if has(&args, "--seconds") {
        // without --clip its number was read as the game's folder
        out.console();
        out.err("错误：--seconds 仅适用于 --clip\n");
        return Ok(2);
    }
    if has(&args, "--self-check") {
        out.console();
        let rows = c.self_check_rows()?;
        for (name, what, present) in &rows {
            out.out(&format!("{}: {} - {what}\n", ljust(name, 8), if *present { "正常" } else { "缺失" }));
        }
        return Ok(if rows.iter().all(|r| r.2) { 0 } else { 1 });
    }
    let positional: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
    let opts = Cli {
        remove: has(&args, "--remove"),
        check: has(&args, "--check"),
        route: route.clone(),
        dxvk: if has(&args, "--dxvk") {
            Some(true)
        } else if has(&args, "--no-dxvk") {
            Some(false)
        } else {
            None
        },
        remix_swap: has(&args, "--remix-swap"),
        vr: has(&args, "--vr"),
        opti_build,
        gpu_pref: !has(&args, "--no-gpu-pref"),
        own_fg,
        feed_helper: has(&args, "--feed-helper"),
        vr_headset: if has(&args, "--vr-headset") {
            Some(true)
        } else if has(&args, "--no-vr-headset") {
            Some(false)
        } else {
            None
        },
        fps_cap,
        highlight_protect: if has(&args, "--highlight-protect") {
            Some(true)
        } else if has(&args, "--no-highlight-protect") {
            Some(false)
        } else {
            None
        },
        own_files,
    };
    if has(&args, "--video") {
        out.console();
        let folder = match positional.first() {
            Some(p) => py::norm(p).to_string_lossy().into_owned(),
            None => c.video_default_dir()?,
        };
        out.out(&format!("视频播放器 -> {folder}\n"));
        let g = {
            let cell = std::cell::RefCell::new(&mut *out);
            let r = c.video_prepare(
                &folder,
                &mut |t| cell.borrow_mut().out(&format!("{t}\n")),
                &mut |pc, m| cell.borrow_mut().out(&prog_line(pc, m)),
            );
            match r {
                Ok(g) => g,
                Err(e) => {
                    cell.borrow_mut().err(&format!("\n错误：{}\n", e.msg));
                    return Ok(1);
                }
            }
        };
        out.out("\n");
        let target = g.exe.clone().unwrap_or_else(|| "None".into());
        let video = Cli {
            remove: opts.remove,
            check: opts.check,
            route: if route.is_empty() { "feeder".into() } else { route },
            dxvk: Some(false),
            gpu_pref: true,
            ..Default::default()
        };
        return cli(c, out, &target, &video, Some(g));
    }
    if has(&args, "--mirror") {
        out.console();
        let folder = c.mirror_default_dir()?;
        out.out(&format!("{} -> {folder}\n", dlss5_mirror::LABEL));
        if positional.is_empty() && !opts.remove && !opts.check {
            let names: Vec<String> = c.mirror_targets()?.iter().map(|t| format!("'{t}'")).collect();
            out.err(&format!("错误：--mirror 需要一个窗口标题，或以下之一：{}\n", names.join(", ")));
            return Ok(2);
        }
        let g = {
            let cell = std::cell::RefCell::new(&mut *out);
            let r = c.mirror_prepare(&folder, &mut |t| cell.borrow_mut().out(&format!("{t}\n")));
            match r {
                Ok(g) => g,
                Err(e) if e.cls == "MirrorError" || e.isa("OSError") => {
                    cell.borrow_mut().err(&format!("error: {}\n", e.msg));
                    return Ok(1);
                }
                Err(e) => return Err(e),
            }
        };
        let target = g.exe.clone().unwrap_or_else(|| "None".into());
        let feeder = Cli {
            remove: opts.remove,
            check: opts.check,
            route: "feeder".into(),
            dxvk: Some(false),
            gpu_pref: true,
            ..Default::default()
        };
        if opts.remove || opts.check {
            return cli(c, out, &target, &feeder, Some(g));
        }
        if !c.mirror_ready(&folder)? {
            let code = cli(c, out, &target, &feeder, Some(g))?;
            if code != 0 {
                return Ok(code);
            }
        }
        match c.mirror_start(&folder, &positional[0]) {
            Ok(()) => {}
            Err(e) if e.cls == "MirrorError" => {
                out.err(&format!("错误：{}\n", e.msg));
                return Ok(1);
            }
            Err(e) => return Err(e),
        }
        out.out(&format!(
            "镜像正在显示“{}” - 按 {} 关闭（日志：{}）\n",
            positional[0],
            dlss5_mirror::HOTKEY,
            dlss5_core::py::path::pjoin(&folder, dlss5_mirror::HELPER_LOG)
        ));
        return Ok(0);
    }
    if let Some(first) = positional.first() {
        out.console();
        return cli(c, out, &py::norm(first).to_string_lossy(), &opts, None);
    }
    if has(&args, "--help") || has(&args, "-h") {
        out.console();
        out.out(&format!("{DOC}\n"));
        return Ok(0);
    }
    if has(&args, "--version") {
        out.console();
        out.out(&format!("{VERSION}\n"));
        return Ok(0);
    }
    start_window()
}

// ------------------------------------------------------------------ the real machine

/// The ported crates.
pub struct Real;

fn sv(v: &[std::path::PathBuf]) -> Vec<String> {
    v.iter().map(|p| p.to_string_lossy().into_owned()).collect()
}

impl AppCore for Real {
    fn games_manual(&self, target: &str) -> PyResult<Game> {
        dlss5_games::games::manual(target)
    }
    fn wants_dxvk(&self, g: &Game) -> PyResult<Option<String>> {
        Ok(dlss5_installer::wants_dxvk(g).map(String::from))
    }
    fn gpu_detect(&self) -> PyResult<(Option<String>, Option<i64>)> {
        Ok(dlss5_gpu::detect())
    }
    fn driver_version(&self) -> PyResult<Option<String>> {
        Ok(dlss5_gpu::driver_version())
    }
    fn community_cached(&self) -> PyResult<J> {
        community::cached(&dlss5_net::net::Net::system())
    }
    fn dlss_detect(&self, g: &Game, sm: Option<i64>, driver: Option<&str>, shared: &J) -> PyResult<Support> {
        let bits = match &g.bitness {
            J::Int(i) if !i.is_zero() => i.to_i64(),
            _ => Some(0),
        };
        let exe = match &g.exe {
            Some(e) => dlss::Exe::Path(e),
            None => dlss::Exe::None,
        };
        let s = dlss::detect(&g.install_dir(), &g.folder, g.api.as_str(), bits, sm, driver, Some(shared), exe)?;
        Ok(Support {
            recommended: s.recommended,
            options: s.options,
            native_dlss: s.native_dlss,
            upscaler: s.upscaler,
            reason: s.reason,
            evidence: s.evidence,
            upscaler_evidence: s.upscaler_evidence,
        })
    }
    fn reliability(&self, g: &Game, route: &str) -> PyResult<(String, String)> {
        let (a, b) = dlss5_installer::reliability(g, route, "", false);
        Ok((a.to_string(), b))
    }
    fn other_vendor(&self) -> PyResult<Option<String>> {
        Ok(dlss5_gpu::other_vendor().map(String::from))
    }
    fn check_supported(&self, g: &Game) -> PyResult<(bool, String)> {
        let (ok, why) = dlss5_installer::check_supported(g);
        Ok((ok, pj::py_str(&why)))
    }
    fn no_dlss_here(&self) -> PyResult<Option<String>> {
        Ok(dlss5_gpu::no_dlss_here())
    }
    fn own_fg_refusal(&self, root: &str, opt: &Options) -> PyResult<String> {
        dlss5_installer::own_fg_refusal(root, opt)
    }
    fn launcher_warning(&self, g: &Game) -> PyResult<String> {
        Ok(dlss5_installer::launcher_warning(g))
    }
    fn find_renodx(&self) -> PyResult<Option<String>> {
        let (local, _all) = dlss5_prefs::find_renodx(false).map_err(|e| PyErr::new(e, ""))?;
        let _ = sv(&_all);
        Ok(local.map(|p| p.to_string_lossy().into_owned()))
    }
    fn plan(&self, g: &Game, opt: &Options) -> PyResult<Vec<String>> {
        dlss5_installer::plan(g, opt)
    }
    fn mfg_warnings(&self, g: &Game, opt: &Options, root: &str) -> PyResult<Vec<String>> {
        Ok(dlss5_installer::mfg_warnings(g, opt, root, &[]))
    }
    fn gpu_pref_line(&self, root: &str, g: &Game, opt: &Options) -> PyResult<String> {
        Ok(dlss5_installer::gpu_pref_line(root, g, opt))
    }
    fn overlay_key_name(&self, default: &str) -> PyResult<String> {
        dlss5_reshade_ini::overlay_key_name_py(default)
    }
    fn ownfg_stored(&self, key: &str) -> PyResult<bool> {
        Ok(!dlss5_ownfg::stored(key)?.is_empty())
    }
    fn ownfg_identify(&self, path: &str) -> PyResult<(String, Vec<(String, String)>)> {
        dlss5_ownfg::identify(&[path.to_string()])
    }
    fn ownfg_store(&self, key: &str, files: &[(String, String)]) -> PyResult<()> {
        dlss5_ownfg::store(key, files).map(|_| ())
    }
    fn vulkan_games_or_none(&self) -> PyResult<J> {
        Ok(match dlss5_prefs::vulkan_games_or_none().map_err(|e| PyErr::new(e, ""))? {
            Some(v) => J::List(v),
            None => J::Null,
        })
    }
    fn vulkan_cleanup_machine(&self, vulkan_games: &J) -> PyResult<bool> {
        Ok(dlss5_vulkan::Vulkan::default().cleanup_machine(vulkan_games))
    }
    fn uninstall(&self, g: &Game, log: &mut dyn FnMut(&str)) -> PyResult<()> {
        dlss5_installer::uninstall(g, log).map(|_| ())
    }
    fn install(&self, g: &Game, opt: &mut Options, log: &mut dyn FnMut(&str), prog: &mut dyn FnMut(i64, &str))
               -> PyResult<Installed> {
        let mut rep = None;
        dlss5_installer::install(g, opt, &mut |_, _, _| Ok(()), prog, log, &mut rep)?;
        let rep = rep.unwrap_or_default();
        Ok(Installed { written: rep.written.len(), warnings: rep.warnings, notes: rep.notes })
    }
    fn video_default_dir(&self) -> PyResult<String> {
        Ok(dlss5_video::default_dir())
    }
    fn video_prepare(&self, folder: &str, log: &mut dyn FnMut(&str), prog: &mut dyn FnMut(i64, &str))
                     -> PyResult<Game> {
        let log = std::cell::RefCell::new(log);
        let prog = std::cell::RefCell::new(prog);
        let pf = |p: i64, m: &str| (prog.borrow_mut())(p, m);
        let lf = |t: &str| (log.borrow_mut())(t);
        dlss5_video::prepare(&dlss5_net::net::Net::system(), folder, Some(&pf), Some(&lf))
    }
    fn mirror_default_dir(&self) -> PyResult<String> {
        Ok(dlss5_mirror::default_dir())
    }
    fn mirror_targets(&self) -> PyResult<Vec<String>> {
        Ok(dlss5_mirror::targets())
    }
    fn mirror_prepare(&self, folder: &str, log: &mut dyn FnMut(&str)) -> PyResult<Game> {
        dlss5_mirror::prepare(folder, log)
    }
    fn mirror_ready(&self, folder: &str) -> PyResult<bool> {
        Ok(dlss5_mirror::ready(folder))
    }
    fn mirror_start(&self, folder: &str, target: &str) -> PyResult<()> {
        dlss5_mirror::start(folder, target).map(|_| ())
    }
    fn options_from_manifest(&self, root: &str) -> PyResult<Option<Options>> {
        dlss5_installer::options_from_manifest(root)
    }
    fn preview_blockers(&self, g: &Game, opt: &Options) -> PyResult<Vec<String>> {
        Ok(dlss5_installer::preview(g, opt)?.blockers)
    }
    fn clip_record(&self, target: &str, seconds: f64, log: &mut dyn FnMut(&str)) -> PyResult<String> {
        dlss5_clip::record(target, seconds, None, log)
    }
    fn own_file_problem(&self, kind: &str, path: &str, g: &Game, opt: &Options) -> PyResult<String> {
        Ok(dlss5_installer::own_file_problem(kind, &J::s(path), g, opt))
    }
    fn self_check_rows(&self) -> PyResult<Vec<(String, String, bool)>> {
        let word = dlss5_i18n::t_in("en", "nav.games", None, &[]);
        Ok(vec![
            ("lang".into(), format!("nav.games = {word}"), word != "nav.games"),
            ("shader".into(), dlss5_reshade_ini::HP_EFFECT.into(), dlss5_installer::hp_source().is_some()),
            (
                "probe".into(),
                "dlss5-probe.addon64, dlss5-probe.addon32".into(),
                dlss5_installer::probe_source(true).is_some() && dlss5_installer::probe_source(false).is_some(),
            ),
            ("mirror".into(), dlss5_mirror::HELPER.into(), dlss5_mirror::helper_source().is_some()),
        ])
    }
}

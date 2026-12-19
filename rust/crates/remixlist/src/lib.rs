//! core/remixlist.py: games that already have an RTX Remix mod, and where
//! to get it. A signpost only: the tool does not install these projects,
//! it adds DLSS 5 to any Remix install once one is there. Entries checked
//! to exist on 2026-09-03; the URL is the authority, not this file.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemixMod {
    pub game: &'static str,
    /// lowercase fragments matched against name/exe/folder
    pub patterns: &'static [&'static str],
    pub mod_: &'static str,
    pub url: &'static str,
    pub note: &'static str,
    /// True only where the project's own .zip release carries the whole
    /// thing, renderer included (".trex/d3d9.dll" in the archive). Checked
    /// 2026-09-03; most projects publish a proxy and ask for NVIDIA's
    /// runtime and a manual rename - those stay a link.
    pub installable: bool,
}

const fn m(
    game: &'static str,
    patterns: &'static [&'static str],
    mod_: &'static str,
    url: &'static str,
    note: &'static str,
    installable: bool,
) -> RemixMod {
    RemixMod { game, patterns, mod_, url, note, installable }
}

/// Community mods, all with a public repository. Checked 2026-09-03.
pub const MODS: &[RemixMod] = &[
    m("Grand Theft Auto IV", &["grand theft auto iv", "gtaiv", "gta 4"],
      "GTAIV RTX Remix Compatibility Mod (xoxor4d)",
      "https://github.com/xoxor4d/gta4-rtx",
      "本工具就是用它测试的；它的运行时已自带 DLSS 5，所以只需要那个运行时文件",
      true),
    m("Need for Speed: Underground 2", &["underground 2", "nfsu2", "speed2"],
      "NFSU2-RTX-Remix (Ekozmaster)",
      "https://github.com/Ekozmaster/NFSU2-RTX-Remix", "", true),
    m("Garry's Mod", &["garry", "gmod"],
      "Garry's Mod RTX Remixed (Xenthio)",
      "https://github.com/Xenthio/garrys-mod-rtx-remixed",
      "需要游戏处于固定功能模式；请阅读其自带说明", false),
    m("Deus Ex", &["deus ex"],
      "Deus Ex Echelon Renderer (onnoj)",
      "https://github.com/onnoj/DeusExEchelonRenderer",
      "先为游戏提供固定功能管线的渲染器", false),
    m("Thief Gold", &["thief gold", "thief"],
      "thief-gold-rtx-remix (Night1099)",
      "https://github.com/Night1099/thief-gold-rtx-remix",
      "NewDark 1.27", false),
    m("The Elder Scrolls III: Morrowind", &["morrowind", "openmw"],
      "Morrowind RTX Remix (BrunchyChineapple)",
      "https://github.com/BrunchyChineapple/Morrowind-RTX-Remix-source",
      "OpenMW 有一组单独的散装文件", false),
    m("Vampire: The Masquerade - Bloodlines", &["bloodlines", "vampire"],
      "VTMB RTX Remix (CattoSalad)",
      "https://github.com/CattoSalad/VTMB-RTX-Remix",
      "更像知识库，而不是一键模组", false),
    m("Prince of Persia: The Sands of Time", &["sands of time", "prince of persia"],
      "pop-sot-rtx (kaminoer)",
      "https://github.com/kaminoer/pop-sot-rtx", "", false),
    m("Saints Row 2", &["saints row 2", "saintsrow2"],
      "sr2-rtx-remix-proxy (BRAGme)",
      "https://github.com/BRAGme/sr2-rtx-remix-proxy", "", false),
    m("Saints Row: The Third", &["saints row the third", "saintsrowthethird"],
      "Saints Row The Third RTX Remix shim (PurrsianMilkman)",
      "https://github.com/PurrsianMilkman/Saints-Row-The-Third-RTX-REMIX-compatibility-mod",
      "仅限 2011 年的 DirectX 9 版本", false),
    m("Red Faction", &["red faction"],
      "RedFaction-RTX (BRAGme)",
      "https://github.com/BRAGme/RedFaction-RTX",
      "版本 1.20 北美版", false),
    m("Total Overdose", &["total overdose"],
      "TotalOverDoseRTXRemix (Utkar5hM)",
      "https://github.com/Utkar5hM/TotalOverDoseRTXRemix", "", false),
    m("Assassin's Creed II", &["assassin's creed ii", "assassinscreediigame", "assassin's creed 2"],
      "ac2-rtx (Kamzik123)",
      "https://github.com/Kamzik123/ac2-rtx",
      "晚于 Remix 面向的年代；效果可能比较粗糙", false),
    m("Populous: The Beginning", &["populous"],
      "Populous-3-RTX-Remix (xmarre)",
      "https://github.com/xmarre/Populous-3-RTX-Remix",
      "用作者的话说，是一个实验", false),
    m("Silent Storm", &["silent storm"],
      "silent-storm-rtx (WormSlayer)",
      "https://github.com/WormSlayer/silent-storm-rtx", "", false),
    m("Dungeon Keeper 2", &["dungeon keeper"],
      "dk2-dxwrapper with path tracing (mencelot)",
      "https://github.com/mencelot/dk2-dxwrapper-with-path-tracing-support", "", false),
    m("Grand Theft Auto: Vice City", &["vice city"],
      "GTA Vice City RTX Remix ASI (GmanRO)",
      "https://github.com/GmanRO/GTA-VICE-CITY-RTX-REMIX-.ASI-compiled-within-linux-", "", false),
    m("Cry of Fear", &["cry of fear"],
      "CryofFear_RTX-REMIX (michaelabilliot)",
      "https://github.com/michaelabilliot/CryofFear_RTX-REMIX", "", false),
    m("Chess Titans", &["chess titans"],
      "Chess-Titans-RTX (Kamilkampfwagen-II)",
      "https://github.com/Kamilkampfwagen-II/Chess-Titans-RTX", "", false),
];

/// Finished games rather than mods: shipped with Remix already inside, so
/// they have a .trex folder from the start and the route works on them.
/// (In Python the third field is `mod` and the fourth `url`, positionally.)
pub const BUILT_IN: &[RemixMod] = &[
    m("Portal with RTX", &["portal with rtx", "portalrtx"],
      "官方版：拥有 Portal 即可免费获得",
      "https://store.steampowered.com/app/2012840/", "", false),
    m("Portal: Prelude RTX", &["prelude rtx"],
      "官方版：免费",
      "https://store.steampowered.com/app/2410180/", "", false),
    m("Half-Life 2 RTX", &["half-life 2 rtx", "hl2rtx"],
      "官方试玩版：免费",
      "https://store.steampowered.com/app/2477290/", "", false),
];

/// Where the rest are: pointed at, not scraped.
pub const MORE: &[(&str, &str)] = &[
    ("所有 Remix 项目，社区列表", "https://www.moddb.com/rtx"),
    ("NVIDIA 的兼容性说明", "https://github.com/NVIDIAGameWorks/rtx-remix/wiki/Compatibility"),
];

pub const RULE_OF_THUMB: &str = "RTX Remix 只支持采用固定功能管线的 DirectX 8/9 游戏 - 大致是 2000 到 2005 年。2010 年之后的游戏除非有人为它写了兼容层，否则无法运行。每个游戏都需要自己的模组，没有通用的。" ;

fn haystack(name: &str, exe: &str, folder: &str) -> String {
    let parts: Vec<&str> = [name, exe, folder].into_iter().filter(|x| !x.is_empty()).collect();
    parts.join(" ").to_lowercase().replace('_', " ")
}

/// The Remix project for this game, or None. Matched on name, executable
/// and folder, because a Steam library folder is often the only place the
/// real title appears.
pub fn match_game(name: &str, exe: &str, folder: &str) -> Option<&'static RemixMod> {
    let hay = haystack(name, exe, folder);
    if dlss5_core::py::strip(&hay).is_empty() {
        return None;
    }
    BUILT_IN.iter().chain(MODS.iter()).find(|e| e.patterns.iter().any(|p| hay.contains(p)))
}

/// What for_library reads off one game: getattr(g, "name") or "",
/// g.exe.name, str(g.folder or ""). `broken` is a game whose attributes
/// raised, which Python's except turns into "no match".
#[derive(Debug, Clone, Default)]
pub struct LibGame {
    pub name: String,
    pub exe_name: String,
    pub folder: String,
    pub broken: bool,
}

/// [(index into games, RemixMod)] for the games that have one.
pub fn for_library(games: &[LibGame]) -> Vec<(usize, &'static RemixMod)> {
    games
        .iter()
        .enumerate()
        .filter(|(_, g)| !g.broken)
        .filter_map(|(i, g)| match_game(&g.name, &g.exe_name, &g.folder).map(|e| (i, e)))
        .collect()
}

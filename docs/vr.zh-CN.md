# 在头显中使用 DLSS 5

[English](vr.md)

简短结论：本工具会注册 ReShade 的 OpenXR 层，ReShade 能够加载进头显画面。但以目前的插件，DLSS 5 处理不会作用于该画面——头显里仍然是游戏自己的画面。本页说明哪些环节能跑通、你的电脑上注册了什么，以及目前从头显中得知的情况。

## 为什么代理 DLL 不够用

**OpenXR** 的 VR 游戏通过 OpenXR 运行时绘制两只眼睛的画面。桌面上的窗口只是它的镜像——事后绘制的副本。

- 代理 DLL（`dxgi.dll`、`d3d11.dll`）或 Vulkan 层挂钩的是游戏自己的设备，绘制的是**镜像**。处理确实运行了，桌面窗口也变了，但头显里什么也看不到（issue #33）。
- ReShade 6 还提供 **OpenXR API 层**（`ReShade64_XR.json`，加载同一个 `ReShade64.dll`）。该层挂钩的是 OpenXR 交换链——也就是双眼实际看到的画面。

所以 VR 需要的是 OpenXR 层，而不是 exe 旁边的 DLL。

**OpenVR / SteamVR** 游戏完全无法通过这一层触达。如果游戏只支持 SteamVR，本页内容都不适用。

## 工具做了什么

在 64 位游戏的设置中勾选 **VR 头显（OpenXR 层）** 并安装。除了路线本身的文件外，安装还会：

1. 把 `ReShade64.dll` 和 `ReShade64_XR.json` 解压到本工具为你保存 Vulkan 层文件的位置旁边；
2. 为**你的用户账户**注册清单：

   ```
   HKCU\Software\Khronos\OpenXR\1\ApiLayers\Implicit
       <path>\ReShade64_XR.json  =  (DWORD) 0
   ```

这项注册与 Vulkan 层一样，**对你的用户全局生效**：注册之后，你启动的每个 OpenXR 程序都会加载 ReShade，而不只是你安装的那款游戏。由 ReShade 自己安装程序写入的注册会被直接沿用，绝不改写。

窗口里的 **VR** 页面会显示是否已注册层以及该层来自谁，列出库中自带 OpenXR 加载器（`openxr_loader.dll`——这是从磁盘上能读到的、游戏走 OpenXR 的唯一证据）的游戏，并提供一个移除**我们**注册项的按钮。卸载最后一个 VR 安装时也会自动移除。

## 已知情况

| | |
|---|---|
| 层能注册、文件能写入、卸载能移除 | 是 |
| ReShade 能加载进 OpenXR 游戏并看到其交换链 | 是（#90，Quest 3：层已加载，ReShade.log 中出现 `xrCreateSwapchain`） |
| 在头显画面上运行 DLSS 5 处理 | **否**——feeder、standalone 插件和 GITC-Uplift 都没有 OpenXR 代码；在 #90 中馈送启动后就停止了，standalone 路线在头显中同样没有运行 |
| 仅支持 SteamVR 的游戏 | 这一层无法触达 |

要在头显中使用 DLSS 5，需要一个能在 OpenXR 交换链上运行的插件，而目前还没有这样的插件。来自头显的报告仍会像其他报告一样进入共享结果列表。

## 如果不起作用

- 先看 **VR** 页面：如果显示 *未注册*，说明安装没有走到那一步——日志抽屉会说明原因（常见的是 `ReShade64.dll` 正被运行中的 Vulkan 或 OpenXR 程序占用；请关闭 SteamVR 和头显自带的软件后重新安装）。
- 游戏旁的 `ReShade.log` 会记录加载了哪个层。完全没有日志，说明我们的任何内容都没有被加载（参见 README 的诊断说明）。
- 每个用户只能有一个层：如果其他工具注册了它自己的 ReShade OpenXR 层副本，我们的层不会叠加注册——页面会给出已注册的文件路径，方便你决定保留哪一个。
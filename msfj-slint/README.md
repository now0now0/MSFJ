# MSFJ Desktop

MSFJ 2.0 的 Windows 原生桌面端，使用 **Rust + Slint + TempoUI** 实现。本目录包含构建随版本发布的 `msfj-slint.exe` 所需的源代码和资源。

## 版本与许可证

- 当前版本：`2.0.0-Alpha.210.3527`
- 许可证：**GPL-3.0-only**，完整条款见仓库根目录的 [`LICENSE`](../LICENSE)
- UI：Slint `=1.19.1`（GPL-3.0-only）
- 组件库：[TempoUI](https://github.com/AxlumLab/TempoUI) `=0.5.1`（MIT）
- Rust edition：2024

Slint 与 TempoUI 的版本在 `Cargo.toml` 中精确锁定，`Cargo.lock` 记录了完整依赖解析结果。

## 目录

```text
msfj-slint/
  Cargo.toml
  Cargo.lock
  build.rs
  src/
    main.rs              窗口、页面与事件绑定
    api.rs               服务器、认证与整合包 API
    auth.rs              GitHub 登录会话与本地校验
    cache.rs             SQLite 服务器缓存
    consent.rs           首次启动协议确认与版本校验
    pcl.rs               PclInstallHelper 调用
    single_instance.rs   单实例、LocalBridge 与 mcnav:// 协议
  ui/
    main.slint           全部桌面界面
  assets/
    icon.rc              嵌入 Windows 图标
    icon.ico
    icon.png
```

`assets/pickaxe.png` 是开发过程资源，不参与当前构建，未包含在源码发布中。

## 构建桌面端

需要：

- Rust 1.95 或更新版本
- Windows 10 / 11 x64
- 以下任一 C/C++ 工具链：
  - MSYS2 MinGW-w64（本版本的发布构建方式）
  - Visual Studio 2022 Build Tools（Desktop development with C++）

### GNU 工具链（已验证）

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
# 在 MSYS2 中安装编译器
# pacman -S mingw-w64-x86_64-gcc

$env:Path = 'C:\msys64\mingw64\bin;' + $env:Path
Set-Location msfj-slint
rustup run stable-x86_64-pc-windows-gnu cargo build --release
```

生成文件：`target/release/msfj-slint.exe`。

### MSVC 工具链

安装 Visual Studio 2022 Build Tools 的 C++ 工作负载后：

```powershell
Set-Location msfj-slint
cargo build --release
```

首次构建会下载并编译 Slint 与 TempoUI，耗时较长。

## PclInstallHelper

整合包安装功能需要与主程序同目录的 `PclInstallHelper.exe`。助手源码位于 [`../pcl-helper`](../pcl-helper)，同样使用 GPL-3.0-only。

在 `pcl-helper` 目录中使用 Windows 自带的 .NET Framework C# 编译器构建：

```powershell
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
& $csc /nologo /target:winexe /optimize+ /out:PclInstallHelper.exe `
  /reference:System.Web.Extensions.dll `
  /reference:System.IO.Compression.dll `
  /reference:System.IO.Compression.FileSystem.dll `
  PclInstallHelper.cs Nbt.cs
```

编译完成后，将 `PclInstallHelper.exe` 放到 `msfj-slint.exe` 同目录即可。开发时可复制到 `msfj-slint/assets/`，程序也会从该目录查找。

源码仓库不附带编译后的助手 exe；正式安装包中已经包含构建好的 `PclInstallHelper.exe`。

## 运行数据

程序不会在源码目录保存用户数据：

```text
%USERPROFILE%\.msfj\cache.db          服务器缓存
  %USERPROFILE%\.msfj\session.json      GitHub 登录会话
  %USERPROFILE%\.msfj\slint-theme.txt   主题
  %USERPROFILE%\.msfj\consent.txt       已同意的协议版本
```

首次启动会要求阅读并同意《用户协议》《隐私政策》与《社区规范》；这些链接在系统浏览器打开，不关闭确认窗口。同意记录以 `accepted=1` 和 `version=2026-12-31` 保存在 `consent.txt`，网站上的「最后更新」日期变化时应同步更新 `CONSENT_VERSION`，客户端会因此重新要求确认。

登录使用 GitHub Device Flow 获取本站 API 会话，随后调用 `https://api.mc-nav-test.top/auth/me` 校验。源码不包含 GitHub 客户端密钥、API 密钥、管理员令牌或任何用户数据。

## 相关链接

- [MSFJ 官网](https://mc-nav-test.top)
- [问题反馈](https://github.com/now0now0/MSFJ/issues)
- [PCL2 官方发布页](https://github.com/Meloong-Git/PCL)

## 许可证

本目录中的桌面端源代码按 **GNU General Public License v3.0 only** 发布。发布或修改后分发时，请保留许可证并随二进制提供对应源码。

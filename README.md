<div align="center">

<h1>MSFJ</h1>

<p><strong>Minecraft Server Finder for Java</strong><br/>
为 Minecraft Java 版玩家打造的服务器导航与整合包管理工具</p>

[![Version](https://img.shields.io/badge/version-2.0.0--Alpha.210.3527-blue?style=flat-square)](https://github.com/now0now0/MSFJ/releases/tag/v2.0.0-Alpha.210.3527)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20x64-0078D6?style=flat-square)](https://github.com/now0now0/MSFJ/releases)
[![License](https://img.shields.io/badge/license-GPL--3.0--only-green?style=flat-square)](LICENSE)

[**官网**](https://mc-nav-test.top) · [**下载桌面端**](https://github.com/now0now0/MSFJ/releases/download/v2.0.0-Alpha.210.3527/MSFJ-2.0.0-Alpha.210.3527-windows-x64-portable.zip) · [**版本发布**](https://github.com/now0now0/MSFJ/releases) · [**问题反馈**](https://github.com/now0now0/MSFJ/issues)

</div>

> [!IMPORTANT]
> 当前版本 **2.0.0-Alpha.210.3527** 是 Alpha 预发布版本，适合愿意尝鲜并反馈问题的玩家。旧版 1.2.0 仍可在 [Releases](https://github.com/now0now0/MSFJ/releases) 中获取。

## 项目简介

**MSFJ（Minecraft Server Finder for Java）** 是一个面向 Minecraft Java 版玩家的服务器导航工具。它把“找服务器”和“进入游戏”放在一起：在桌面端筛选感兴趣的服务器，查看版本与整合包信息，选择带 `.mrpack` 的整合包服务器后，可以直接交给本机 PCL2 安装，并把服务器同步进多人游戏列表。

新版桌面端使用 **Rust + Slint + TempoUI** 原生构建，界面轻量、启动迅速；官网同时提供网页提交与建服教程，玩家可以一起补充更多值得常驻的整合包服务器。

## 功能亮点

### 找到下一台想常驻的服务器

- 推荐页与服务器列表，支持按名称、地址和版本搜索
- 服务器详情、在线状态、整合包名称与完整模组列表
- 每天换一批推荐，也支持从外部服务器源混合发现
- SQLite 本地缓存：网络恢复后完整刷新快照，断网时仍可浏览

### 从找服到开玩

- 通过本机 **PclInstallHelper** 把 `.mrpack` 交给 PCL2 安装
- 自动写入服务器地址到 `servers.dat`，保留原有服务器列表
- 安装前校验登录状态；失败时自动恢复旧文件
- 可指定 PCL2 路径，兼容 PCL2 2.13.1.1 等常用版本

### 原生桌面体验

- Slint 1.19.1 + TempoUI 0.5.1，无内置浏览器壳
- 推荐 / 服务器 / 百宝箱 / 设置四页导航
- 百宝箱包含启动器库、官网提交入口与“想建服务器？”教程弹窗
- 8 套调色盘、卡片停靠反馈、详情页滑入与返回过渡
- 单实例启动，重复打开会唤醒已有窗口
- 首次启动展示《用户协议》《隐私政策》《社区规范》确认，同意后在本机保存确认版本
- 设置页提供用户协议、隐私政策、社区规范与开源许可入口
- 单文件 exe，无需安装 Java 即可运行客户端

### 官网与社区

- [官网](https://mc-nav-test.top) 提供服务器搜索、版本与分类筛选及 Windows 便携版下载
- `/submit` 面向需要安装整合包的模组服务器，整合包名称和链接必填
- 官网不保存独立登录，每次提交都会重新验证本机桌面端的登录状态
- 管理后台审核提交内容，支持修改、通过、拒绝与封禁
- 桌面端“想建服务器？”弹窗与提交页教程一致，网站链接点击后不会关闭弹窗
- 官网页脚与提交页提供用户协议、隐私政策、社区规范与开源许可入口

## 下载与安装

### 当前版本

| 项目 | 内容 |
| --- | --- |
| 版本号 | `2.0.0-Alpha.210.3527` |
| 发布渠道 | Alpha 预发布 |
| 安装包 | `MSFJ-2.0.0-Alpha.210.3527-windows-x64-portable.zip` |
| 支持系统 | Windows 10 / 11 x64 |
| 桌面端技术栈 | Rust、Slint 1.19.1、TempoUI 0.5.1、SQLite |
| 官网技术栈 | React、Cloudflare Workers、D1 |
| 许可证 | GPL-3.0-only |

**下载地址：**

- [GitHub Release](https://github.com/now0now0/MSFJ/releases/tag/v2.0.0-Alpha.210.3527)
- [官网直接下载](https://mc-nav-test.top/download/latest)（由 `mc-nav-test.top` 直接提供 ZIP，不跳转第三方网盘）

### 运行步骤

1. 下载并解压 `MSFJ-2.0.0-Alpha.210.3527-windows-x64-portable.zip`。
2. 进入解压后的文件夹，双击运行 `msfj-slint.exe`。
3. 需要安装整合包时，在“设置”中使用 GitHub 登录，并按需选择 PCL2 路径。
4. 保留同目录的 `PclInstallHelper.exe`，不要只移动主程序。

> [!NOTE]
> 当前安装包未做代码签名，Windows SmartScreen 可能提示“已保护你的电脑”。选择“更多信息 → 仍要运行”即可。客户端本身无需单独安装 Java；启动 Minecraft 与 PCL2 仍需要各自对应的 Java 环境。

## PCL2 整合包安装

1. 在桌面端“设置”中完成 GitHub 登录。
2. 在服务器列表中找到提供 `.mrpack` 直链的整合包服务器，进入详情页。
3. 点击“安装整合包到 PCL2”，客户端会下载整合包并调用同目录的 `PclInstallHelper.exe`。
4. PCL2 会自动导入整合包，并把服务器地址加入多人游戏列表。

> 只有整合包页面、没有 `.mrpack` 直链的服务器仍可浏览和复制地址，但无法一键安装。提交时填写整合包页面或 `.mrpack` 直链均可。

## 数据目录

客户端数据保存在当前用户目录下，升级或替换 exe 不会清除这些文件：

```text
%USERPROFILE%\.msfj\cache.db           # 服务器列表缓存
%USERPROFILE%\.msfj\session.json       # GitHub 登录会话（当前服务端有效期 30 天）
%USERPROFILE%\.msfj\slint-theme.txt    # 调色盘主题
%USERPROFILE%\.msfj\consent.txt        # 已同意的法律文件版本
```

如果页面显示“尚未登录”，通常是会话已过期或被主动退出。重新点击“GitHub 登录”即可，更新程序本身不会删除登录凭证。

## 当前版本说明

`2.0.0-Alpha.210.3527` 是 2.0 分支的首个公开 Alpha 版本，主要变化包括：

- 全新的 Slint 桌面端，替代旧版 Compose 客户端
- 全新官网首页、整合包服务器提交页与管理后台
- 百宝箱加入“提交服务器”和“想建服务器？”教程弹窗
- 官网与桌面端统一建服教程，并保持网站链接点击不关闭弹窗
- 官网直接托管并分发 Windows 便携包，下载按钮不再跳转版本列表或第三方页面
- 官网与桌面端补齐《用户协议》《隐私政策》《社区规范》与开源许可；桌面端首次启动需确认，文档版本更新后会重新提示
- 修复登录会话写入与启动校验竞态，避免新会话被误删

完整更新内容见 [v2.0.0-Alpha.210.3527 发布说明](https://github.com/now0now0/MSFJ/releases/tag/v2.0.0-Alpha.210.3527)。

## 协议与隐私

- [用户协议](https://mc-nav-test.top/terms)
- [隐私政策](https://mc-nav-test.top/privacy)
- [社区规范](https://mc-nav-test.top/guidelines)
- [开源许可](https://mc-nav-test.top/licenses)

桌面端在 `%USERPROFILE%\.msfj\consent.txt` 中保存确认记录；当前文档版本为 `2026-12-31`，文档更新后会自动重新要求确认。

## 常见问题

<details>
<summary><strong>SmartScreen 拦截了程序怎么办？</strong></summary>

当前版本未做代码签名，点击“更多信息 → 仍要运行”即可。请只从本仓库 Releases 或官网下载安装包。
</details>

<details>
<summary><strong>为什么更新 exe 后显示“尚未登录”？</strong></summary>

登录会话保存在 `%USERPROFILE%\.msfj\session.json`，不在 exe 内。更新程序不会删除会话文件；显示未登录通常是原会话已过期（当前有效期 30 天）或曾被主动退出。重新登录即可。
</details>

<details>
<summary><strong>为什么只能提交整合包服务器？</strong></summary>

MSFJ 当前专注于需要安装整合包的模组服务器。普通生存、PVP、小游戏等不需要整合包的服务器暂不收录，提交页的“整合包名称”和“整合包链接”均为必填项。
</details>

<details>
<summary><strong>点击建服教程里的网站会关闭弹窗吗？</strong></summary>

不会。桌面端会调用系统默认浏览器打开链接，官网会在新标签页打开链接；教程弹窗会保持打开，只有“关闭”按钮或 `Esc`（官网）会关闭它。
</details>

## 问题反馈

遇到问题时请先确认使用的是最新版本，然后在 [Issues](https://github.com/now0now0/MSFJ/issues) 中反馈，并尽量提供：

- MSFJ 版本号与 Windows 版本
- 问题发生步骤与预期结果
- 相关截图或日志（请勿包含账号令牌、Cookie、密钥或个人信息）

## 源码与开源范围

桌面端基于 GPL-3.0-only 的 Slint 构建，为满足桌面端分发对应的源码要求，本仓库公开构建当前 `2.0.0-Alpha.210.3527` 桌面端所需的源代码：

- [`msfj-slint/`](msfj-slint/)：桌面端全部 Rust / Slint 源码、资源、`Cargo.toml`、`Cargo.lock` 与构建说明（GPL-3.0-only）
- [`pcl-helper/`](pcl-helper/)：随安装包分发的 PCL2 安装助手源码与构建说明（GPL-3.0-only）

官网前端、管理后台、后端 API Worker、数据库结构与数据、部署脚本、服务器配置、Cloudflare 绑定和发布环境工具不作为桌面端的一部分公开。仓库不包含任何密钥、账号口令、用户会话或生产数据。

桌面端依赖版本在 `Cargo.toml` 与 `Cargo.lock` 中锁定：Slint `1.19.1`（GPL-3.0-only）、TempoUI `0.5.1`（MIT），其余第三方依赖遵循各自许可证。完整的 Windows 构建步骤见 [`msfj-slint/README.md`](msfj-slint/README.md) 与 [`pcl-helper/README.md`](pcl-helper/README.md)。

当前公开源码对应 `2.0.0-Alpha.210.3527` Windows 便携包；后续桌面版本将同步更新对应源码。

## 许可证

本项目采用 **GNU General Public License v3.0 only（GPL-3.0-only）** 发布，详见 [LICENSE](LICENSE)。

Slint 的 GPLv3 版本要求衍生作品以 GPLv3 分发；TempoUI 使用 MIT 许可证。Minecraft 是 Mojang Studios 的商标，本项目与 Mojang Studios、Microsoft、PCL2、Modrinth、CurseForge 等第三方均无隶属关系。

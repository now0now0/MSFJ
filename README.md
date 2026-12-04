# MSFJ · Minecraft Server Finder for Java

MSFJ 是面向 Java 版 Minecraft 的服务器导航器：浏览服务器、查看在线人数、按版本/分类筛选、浏览启动器库，并可将整合包交给 PCL2 安装。

当前版本：**1.2.0**

## 下载

- Windows 便携版：[minecraftserverfinderforjava-1.2.0-windows-x64-portable.zip](https://github.com/now0now0/MSFJ/releases/download/v1.2.0/minecraftserverfinderforjava-1.2.0-windows-x64-portable.zip)
- 所有版本：<https://github.com/now0now0/MSFJ/releases>
- 网页版：<https://mc-nav-test.top>

便携版解压后运行：

```text
minecraftserverfinderforjava.exe
```

支持 Windows 10/11 x64，无需单独安装 Java。

## 功能

- 推荐页：每日固定 6 个服务器，可换一批
- 服务器列表：搜索、版本筛选、分类、分页、在线人数
- 服务器详情：地址复制、在线人数、原网址、整合包页面
- 启动器库：PCL2、HMCL、Prism、Modrinth 等 13 个启动器
- 提交服务器：名称、地址、版本、简介，提交后进入审核
- 设置：关于、更新检查、SQLite 缓存清理、调色盘
- 调色盘：8 套主题色，选择后立即生效并持久化
- 网页版登录桌面版：网页登录 GitHub 后，点击「登录桌面版」同步会话
- 单实例：重复启动会置顶已打开的窗口
- PCL2 整合包安装：`PclInstallHelper v0.3`，无控制台、无弹窗
- SQLite 本地缓存：网络失败时自动显示缓存
- 开屏动画、页面切换动画、镐子加载动画
- 全部界面中文

## PCL2 整合包安装

1. 在网页版登录 GitHub
2. 网页右上角点击「登录桌面版」
3. 打开服务器详情，点击「安装整合包到 PCL2」
4. 主程序静默校验登录后，通过同目录的 `PclInstallHelper.exe` 调起 PCL2

`PclInstallHelper.exe` 与主程序位于同一目录；可通过环境变量 `PCL_PATH` 指定 PCL2 路径。

## 数据目录

```text
%USERPROFILE%\.msfj\cache.db     # 服务器缓存
%USERPROFILE%\.msfj\session.json # 登录会话
%USERPROFILE%\.msfj\theme.txt    # 调色盘主题
```

## 技术栈

- Kotlin 2.0.21
- Compose Multiplatform 1.7.3（Desktop/JVM）
- Material 3
- OkHttp 4.12.0
- SQLite JDBC 3.46.1.0
- kotlinx.serialization

全部依赖均为免费/开源。

## 接口

- `GET https://api.mc-nav-test.top/servers`
- `POST https://api.mc-nav-test.top/submit`
- `GET https://api.mc-nav-test.top/auth/me`

## 说明

本仓库主要用于发布说明和编译后的安装包。

服务器信息由社区提交，请注意甄别。

## 许可证

本项目采用 [GNU GPLv3](https://github.com/now0now0/MSFJ/blob/main/LICENSE) 开源。Slint 的 GPLv3 版本要求衍生作品同样以 GPLv3 分发。

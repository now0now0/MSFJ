# PclInstallHelper

MSFJ 的 PCL2 整合包安装助手，版本 `0.5.0.0`。桌面端完成 `.mrpack` 下载后，会以子进程方式调用本助手；助手等待 PCL2 完成导入，并把服务器地址合并到 `servers.dat`。

- 许可证：**GPL-3.0-only**，完整条款见仓库根目录的 [`LICENSE`](../LICENSE)
- 运行环境：Windows 10 / 11 x64 与 .NET Framework 4.x
- 不依赖第三方 NuGet 包

## 文件

```text
pcl-helper/
  PclInstallHelper.cs   命令行入口、整合包预检、PCL2 调用、servers.dat 写入
  Nbt.cs                NBT 读写实现，用于修改 servers.dat
  README.md
```

## 构建

使用 Windows 自带的 .NET Framework 4 C# 编译器（`csc.exe`），无需安装 Visual Studio 或 .NET SDK：

```powershell
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
& $csc /nologo /target:winexe /optimize+ /out:PclInstallHelper.exe `
  /reference:System.Web.Extensions.dll `
  /reference:System.IO.Compression.dll `
  /reference:System.IO.Compression.FileSystem.dll `
  PclInstallHelper.cs Nbt.cs
```

把生成的 `PclInstallHelper.exe` 放到 `msfj-slint.exe` 同目录。当前源码已验证可由上述命令成功编译，程序集版本为 `0.5.0.0`。

## 调用方式

桌面端会传入以下参数：

```text
PclInstallHelper.exe --pack <整合包路径> --name <服务器名> --server <地址>
  --restart --server-name <服务器名> --timeout 3600 --result <结果 JSON>
```

助手只在安装流程中使用临时文件和 PCL2 的 `modpack.mrpack` 启动钩子；完成后把结果写入 `--result` 指定的 JSON 文件。它不会读取 MSFJ 登录会话，也不会向官网提交数据。

## 许可证

本目录中的安装助手源代码按 **GNU General Public License v3.0 only** 发布。

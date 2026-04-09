# Pincer（beta）

一款基于 Rust + egui 的 Windows 截图工具，支持区域截图、全屏截图、图片编辑和多种格式导出。

## 功能特性

### 截图功能

- **区域截图** - 拖拽选择矩形区域，实时显示尺寸
- **全屏截图** - 一键捕获主显示器完整画面
- **智能隐藏** - 截图时自动最小化窗口，避免截取自身

### 编辑工具

| 工具  | 说明          |
| --- | ----------- |
| 画笔  | 自由绘制，支持可变线宽 |
| 箭头  | 带箭头的指向线     |
| 直线  | 两点连线        |
| 矩形  | 矩形框，支持填充模式  |
| 椭圆  | 椭圆框         |
| 文字  | 添加文字标注      |
| 马赛克 | 区域模糊处理      |
| 橡皮擦 | 移除标注图层      |

### 导出选项

- **PNG** - 无损格式，支持透明度
- **JPEG** - 可调质量（1-100）
- **剪贴板** - 一键复制到系统剪贴板
- 自动生成带时间戳的文件名

### 系统集成

- **系统托盘** - 最小化到托盘，右键菜单快速操作
- **全局快捷键** - 无需切换窗口即可截图
- **高 DPI 支持** - 自动适配显示器缩放

## 快捷键

| 快捷键                       | 功能     |
| ------------------------- | ------ |
| `Ctrl+Shift+A`            | 区域截图   |
| `Ctrl+Shift+F`            | 全屏截图   |
| `Ctrl+S`                  | 保存截图   |
| `Ctrl+C`                  | 复制到剪贴板 |
| `Ctrl+Z`                  | 撤销     |
| `Ctrl+Shift+Z` / `Ctrl+Y` | 重做     |
| `Escape`                  | 取消/退出  |

## 安装

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/yourusername/pincer.git
cd pincer

# 构建
cargo build --release

# 运行
cargo run --release
```

### 系统要求

- Windows 8.1 或更高版本
- Rust 1.70+（用于编译）

## 项目结构

```
pincer/
├── src/
│   ├── main.rs              # 应用入口
│   ├── app.rs               # 主应用状态机
│   ├── capture/             # 屏幕截图模块
│   │   ├── mod.rs
│   │   └── screen_capture.rs
│   ├── selection/           # 区域选择模块
│   │   ├── mod.rs
│   │   └── rect_selector.rs
│   ├── editor/              # 编辑工具模块
│   │   ├── mod.rs
│   │   └── tools.rs
│   ├── save/                # 保存导出模块
│   │   ├── mod.rs
│   │   └── export.rs
│   ├── ui/                  # UI 组件模块
│   │   ├── mod.rs
│   │   ├── toolbar.rs
│   │   └── editor_panel.rs
│   └── tray.rs              # 系统托盘模块
├── Cargo.toml
├── LICENSE
└── README.md
```

## 技术栈

| 依赖           | 版本   | 用途                 |
| ------------ | ---- | ------------------ |
| eframe       | 0.31 | egui 应用框架          |
| egui         | 0.31 | 即时模式 GUI           |
| egui\_extras | 0.31 | 扩展组件               |
| image        | 0.25 | 图片处理               |
| xcap         | 0.9  | 屏幕截图（Windows DXGI） |
| rfd          | 0.15 | 原生文件对话框            |
| arboard      | 3.4  | 剪贴板操作              |
| chrono       | 0.4  | 时间戳生成              |
| tray-icon    | 0.22 | 系统托盘图标             |

## 应用状态机

```
  ┌───────┐  start_capture  ┌───────────┐
  │ 空闲  │────────────────>│ 选区中    │
  └───┬───┘                 └─────┬─────┘
      ^                           │ confirm(确认)
      │ cancel(取消)              v
      │                     ┌──────────┐
      │<────────────────────│ 编辑中   │
      │    cancel(取消)     └──────────┘
```

## 开发

### 代码规范

- 所有公共函数必须有文档注释（`///`）
- 模块必须有模块级文档（`//!`）
- 注释使用中文

### 构建

```bash
# 开发模式
cargo build

# 发布模式
cargo build --release

# 运行测试
cargo test
```

## 许可证

本项目采用 [GNU General Public License v3.0](LICENSE) 许可证。

```
Copyright (C) 2025 Pincer Contributors

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.
```

## 贡献

欢迎提交 Issue 和 Pull Request！

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add some amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

## 致谢

- [egui](https://github.com/emilk/egui) - 优秀的即时模式 GUI 框架
- [xcap](https://github.com/nashaofu/xcap) - 跨平台屏幕截图库
- [image](https://github.com/image-rs/image) - Rust 图片处理库


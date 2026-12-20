# 在容器中编译 Linux 内核 / C/C++ 项目

## 环境安装

1. 在终端运行 `shkmcode` 打开环境安装菜单；
2. 选择 **内核与 C/C++ 编译（GCC/Clang/Make/Bison/Flex/OpenSSL/ELF）**，脚本会按当前发行版安装：
   - 基础工具：`build-essential` / `build-base`、`gcc`/`g++`/`clang`、`make`、`cmake`
   - 内核常用：`bison`、`flex`、`libssl-dev`/`openssl-dev`、`libelf-dev`/`elfutils-dev`、`bc`、`perl`、`python3`、`kmod`、`cpio`、`xz`/`zstd`、`ccache`
3. 也可单独选择「Kotlin / Android 开发（JDK + Android SDK）」场景编译 APK（需要 Debian/Ubuntu 镜像）。

## 终端使用建议

- 长构建使用 `tmux`，避免切后台被系统回收：
  ```sh
  tmux new -s build
  make -j$(nproc)
  # 按 Ctrl-b d 暂离，之后 tmux attach -t build 回来
  ```
- 编译内核前建议在 4GB+ 内存设备上启用 zram/swap，或使用远程 SSH 工作区连接性能更强的服务器编译。
- 运行 `shkmcode` 可随时重新打开环境安装菜单；终端已支持 PTY 交互、ANSI 颜色、多标签、字体缩放与软键盘功能键行。
- 如果终端首次进入提示容器初始化，选择「自动安装依赖」即可；已选择手动安装的设备可运行 `shkmcode` 单独安装场景。

#!/bin/sh
# 场景：内核 / C/C++ / 交叉编译（GCC/Clang + Make/CMake + Bison/Flex + OpenSSL/ELF 工具 + 常见内核构建依赖）
scenario_name_kernel() { echo "内核与 C/C++ 编译（GCC/Clang/Make/Bison/Flex/OpenSSL/ELF）"; }
install_scenario_kernel() {
    ask_mirror
    echo ""
    echo "正在更新软件包列表..."
    pkg_update || { echo "${C_RED}更新软件包列表失败，请检查网络后重试。${C_RESET}"; return 1; }
    pkgs="$BASE_PKGS"
    case "$PMGR" in
        apk)    pkgs="$pkgs build-base clang make cmake bison flex openssl-dev elfutils-dev bc linux-headers perl python3 kmod cpio xz zstd ccache diffutils" ;;
        apt)    pkgs="$pkgs build-essential clang make cmake bison flex libssl-dev libelf-dev bc linux-headers-generic perl python3 kmod cpio xz-utils zstd ccache diffutils" ;;
        dnf|yum) pkgs="$pkgs gcc gcc-c++ clang make cmake bison flex openssl-devel elfutils-libelf-devel bc perl python3 kmod cpio xz zstd ccache diffutils" ;;
        pacman) pkgs="$pkgs base-devel clang make cmake bison flex openssl bc perl python kmod cpio xz zstd ccache diffutils" ;;
    esac
    echo ""
    echo "将安装：$pkgs"
    printf "确认开始安装？[Y/n]: "
    read confirm
    case "$confirm" in n|N) echo "已取消。"; return 2 ;; esac
    echo ""
    echo "开始安装（可能需要较长时间，请保持前台并开启后台保活）..."
    pkg_add $pkgs || return 1
    echo ""
    echo "${C_GREEN}内核 / C/C++ 构建环境就绪。${C_RESET}"
    echo "  编译内核建议：在 4GB+ 内存设备上使用 zram/swap，配合 tmux 运行长构建："
    echo "    tmux new -s kbuild 'make -j$(nproc)'"
    echo "  通过 SSH 工具或 Shizuku/Root 工具可操作宿主机或远程服务器；详情见 ~/.shkmcode/docs/advanced/build-linux-kernel.md"
    return 0
}

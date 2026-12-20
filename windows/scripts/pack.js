const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const root = path.resolve(__dirname, '..');
const electronDist = path.join(root, 'node_modules', 'electron', 'dist');
const outRoot = path.join(root, 'dist');
const outDir = path.join(outRoot, 'ShkmCode-win32-x64');
const appDir = path.join(outDir, 'resources', 'app');

function copyDir(src, dest) {
  fs.mkdirSync(dest, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const s = path.join(src, entry.name);
    const d = path.join(dest, entry.name);
    if (entry.isDirectory()) copyDir(s, d);
    else fs.copyFileSync(s, d);
  }
}

function main() {
  if (!fs.existsSync(electronDist)) {
    console.error('未找到 Electron 运行库，请先在 windows 目录执行 npm install');
    process.exit(1);
  }
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });
  copyDir(electronDist, outDir);

  // 重命名主程序
  const exe = path.join(outDir, 'electron.exe');
  if (fs.existsSync(exe)) fs.renameSync(exe, path.join(outDir, 'ShkmCode.exe'));

  // 移除 Electron 默认示例应用
  const defaultAsar = path.join(outDir, 'resources', 'default_app.asar');
  if (fs.existsSync(defaultAsar)) fs.rmSync(defaultAsar, { force: true });

  // 写入精简后的应用文件
  fs.mkdirSync(appDir, { recursive: true });
  const pkg = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
  const appPkg = {
    name: pkg.name,
    productName: pkg.productName,
    version: pkg.version,
    description: pkg.description,
    main: 'main.js',
    author: pkg.author,
    license: pkg.license
  };
  fs.writeFileSync(path.join(appDir, 'package.json'), JSON.stringify(appPkg, null, 2));
  fs.copyFileSync(path.join(root, 'main.js'), path.join(appDir, 'main.js'));
  fs.copyFileSync(path.join(root, 'preload.js'), path.join(appDir, 'preload.js'));
  copyDir(path.join(root, 'renderer'), path.join(appDir, 'renderer'));
  fs.writeFileSync(path.join(outDir, 'README.txt'),
    'ShkmCode for Windows (portable)\r\n\r\n' +
    '1. 先在本机安装 Pi CLI（pi 命令已在 PATH 中）：https://pi.dev\r\n' +
    '2. 双击 ShkmCode.exe 启动\r\n' +
    '3. 在应用内选择工作区文件夹；模型登录沿用 Pi 的 ~/.pi/agent 配置（可在命令行运行 pi 输入 /login）\r\n\r\n' +
    '本目录为免安装便携版，复制整个文件夹即可移动。\r\n' +
    '仓库：https://github.com/xsd999333sensei/ShkmCode\r\n'
  );

  console.log('已生成便携版目录:', outDir);

  // 尝试打包 zip
  const zipPath = path.join(outRoot, 'ShkmCode-Windows-x64-portable.zip');
  if (fs.existsSync(zipPath)) fs.rmSync(zipPath, { force: true });
  try {
    execFileSync('powershell', ['-NoProfile', '-Command',
      `Compress-Archive -Path '${outDir}' -DestinationPath '${zipPath}' -Force`],
      { stdio: 'inherit' });
    console.log('已生成 zip:', zipPath);
  } catch (e) {
    console.warn('zip 打包失败（便携目录仍可用）:', e.message);
  }
}

main();

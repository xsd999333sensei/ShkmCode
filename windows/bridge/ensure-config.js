#!/usr/bin/env node
'use strict';
/* 在启动 DeepSeek Harness 前确保 profile 使用本地 Pi provider（pi-local -> http://127.0.0.1:17321/v1） */
const fs = require('fs');
const os = require('os');
const path = require('path');

const DSH_HOME = process.env.DSH_HOME || path.join(os.homedir(), '.dsh');
const PROFILE = process.env.DSH_DESKTOP_PROFILE || 'desktop';
const homePatch = path.join(DSH_HOME, 'cordis.patch.yml');
const profileDir = path.join(DSH_HOME, 'profiles', PROFILE);
const profilePatch = path.join(profileDir, 'cordis.patch.yml');

function backup(file) {
  try {
    if (fs.existsSync(file) && !fs.existsSync(file + '.shkmcode.bak')) fs.copyFileSync(file, file + '.shkmcode.bak');
  } catch {}
}

const providerEntry = `- insert:
    - id: llm-pi-ai-pi-local
      name: "@deepseek-ai/dsh-llm-pi-ai/provider"
      config:
        provider: pi-local
        displayName: Pi Agent
        api: openai-completions
        baseURL: http://127.0.0.1:17321/v1
        apiKeyEnv: SHKMCODE_PI_KEY
        models:
          - id: pi
            name: Pi Agent
            contextWindow: 1000000
            maxTokens: 128000
            input:
              - text
`;

try {
  fs.mkdirSync(DSH_HOME, { recursive: true });
  fs.mkdirSync(profileDir, { recursive: true });
  backup(homePatch);
  let hp = fs.existsSync(homePatch) ? fs.readFileSync(homePatch, 'utf8') : '';
  if (!/id:\s*llm-pi-ai-pi-local/.test(hp)) {
    if (hp && !hp.endsWith('\n')) hp += '\n';
    hp += (hp.trim() ? '\n' : '') + providerEntry;
    fs.writeFileSync(homePatch, hp, 'utf8');
  }

  backup(profilePatch);
  let pp = fs.existsSync(profilePatch) ? fs.readFileSync(profilePatch, 'utf8') : '';
  // 移除旧版手工测试插入的 pi-local 提供商（如有），provider 改由 home patch 提供
  pp = pp.replace(/^      pi-local:\n(?:        [^\n]*\n|          - [^\n]*\n|            [^\n]*\n|              - [^\n]*\n)*/m, '');
  const blockRe = /(- id: agent-default-model\n(?:[ \t]+[^\n]*\n|\n)*)/m;
  const m = blockRe.exec(pp);
  if (m) {
    let block = m[1];
    block = block.replace(/^(\s*provider:\s*).*$/m, '$1pi-local');
    block = block.replace(/^(\s*model:\s*).*$/m, '$1pi');
    block = block.replace(/^\s*reasoningEffort:.*\n?/m, '');
    pp = pp.slice(0, m.index) + block + pp.slice(m.index + m[0].length);
  } else {
    const entry = `- id: agent-default-model\n  name: "@deepseek-ai/dsh-agent-default-model"\n  config:\n    provider: pi-local\n    model: pi\n`;
    pp = entry + (pp.trim() ? '\n' + pp : '');
  }
  fs.writeFileSync(profilePatch, pp, 'utf8');
} catch (err) {
  console.error('[ensure-config]', err && err.message ? err.message : err);
  process.exitCode = 1;
}

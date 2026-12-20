#!/usr/bin/env node
'use strict';
/*
 * ShkmCode Pi bridge
 * 暴露 OpenAI Chat Completions 兼容端点给 DeepSeek Harness UI，实际执行本机 Pi Agent（pi --mode rpc）。
 * 端口固定 127.0.0.1:17321；DSH 通过自定义 provider "pi-local" 调用。
 */
const http = require('http');
const fs = require('fs');
const os = require('os');
const path = require('path');
const crypto = require('crypto');
const { spawn } = require('child_process');

const PORT = Number(process.env.SHKMCODE_PI_PORT || 17321);
const HOST = '127.0.0.1';
const APP_DIR = process.env.SHKMCODE_APP_DIR || path.resolve(__dirname, '..');
const LOG_DIR = process.env.SHKMCODE_LOG_DIR || path.join(process.env.LOCALAPPDATA || os.homedir(), 'ShkmCode');
const LOG_FILE = path.join(LOG_DIR, 'pi-bridge.log');
const SESSION_DIR = process.env.PI_CODING_AGENT_SESSION_DIR || path.join(LOG_DIR, 'pi-sessions');

function log(...args) {
  const line = `[${new Date().toISOString()}] ${args.map((a) => typeof a === 'string' ? a : JSON.stringify(a)).join(' ')}`;
  try { fs.mkdirSync(LOG_DIR, { recursive: true }); fs.appendFileSync(LOG_FILE, line + '\n'); } catch {}
  if (process.env.SHKMCODE_PI_DEBUG === '1') console.error(line);
}

function findNode() {
  if (process.env.SHKMCODE_NODE && fs.existsSync(process.env.SHKMCODE_NODE)) return process.env.SHKMCODE_NODE;
  const candidates = [
    path.join(APP_DIR, 'dsh-app', 'resources', 'runtime', 'primary-runtime', 'dependencies', 'node', 'bin', 'node.exe'),
    path.join(APP_DIR, 'resources', 'runtime', 'primary-runtime', 'dependencies', 'node', 'bin', 'node.exe')
  ];
  for (const c of candidates) if (fs.existsSync(c)) return c;
  return process.execPath;
}

function findPiCli() {
  const candidates = [
    process.env.SHKMCODE_PI_CLI,
    path.join(APP_DIR, 'pi-runtime', 'pi-coding-agent', 'dist', 'bundle', 'cli.js'),
    path.join(process.env.APPDATA || '', 'npm', 'node_modules', '@earendil-works', 'pi-coding-agent', 'dist', 'bundle', 'cli.js')
  ].filter(Boolean);
  for (const c of candidates) if (fs.existsSync(c)) return c;
  return candidates[0];
}

const NODE_BIN = findNode();
const PI_CLI = findPiCli();
try { fs.mkdirSync(SESSION_DIR, { recursive: true }); } catch {}

function textOf(content) {
  if (typeof content === 'string') return content;
  if (Array.isArray(content)) {
    return content.map((part) => {
      if (!part) return '';
      if (typeof part === 'string') return part;
      if (part.type === 'text' && typeof part.text === 'string') return part.text;
      return '';
    }).filter(Boolean).join('\n');
  }
  return '';
}

function systemText(messages) {
  return (messages || []).filter((m) => m && m.role === 'system').map((m) => textOf(m.content)).join('\n');
}

function cleanUserText(raw) {
  let t = String(raw || '').trim();
  if (!t) return '';
  // 去掉 DSH 注入的上下文块（<system-reminder> 等），只保留真实用户输入
  for (let i = 0; i < 4; i++) {
    const next = t.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/gi, '').trim();
    if (next === t) break;
    t = next;
  }
  if (!t) return '';
  if (/^<(runtime-context|ptc-mode|time-context|context|environment)[\s>]/i.test(t)) return '';
  return t;
}

function lastUserText(messages) {
  const arr = messages || [];
  for (let i = arr.length - 1; i >= 0; i--) {
    const m = arr[i];
    if (m && m.role === 'user') {
      const t = cleanUserText(textOf(m.content));
      if (t) return t;
    }
  }
  return '';
}

function firstUserText(messages) {
  for (const m of messages || []) {
    if (m && m.role === 'user') {
      const t = cleanUserText(textOf(m.content));
      if (t) return t;
    }
  }
  return '';
}

function extractCwd(sysText) {
  const m = /Current working directory:\s*("(?:[^"\\]|\\.)*")/.exec(sysText || '');
  if (m) {
    try {
      const dir = JSON.parse(m[1]);
      if (dir && fs.existsSync(dir)) return dir;
    } catch {}
  }
  const fallback = process.env.SHKMCODE_PI_WORKSPACE || os.homedir();
  try { if (fs.existsSync(fallback)) return fallback; } catch {}
  return os.homedir();
}

function makeTitle(messages) {
  const user = lastUserText(messages);
  let texts = [];
  try {
    const match = /(\[[\s\S]*\])/.exec(user);
    if (match) {
      const arr = JSON.parse(match[1]);
      if (Array.isArray(arr)) texts = arr.map((x) => (x && typeof x.text === 'string' ? x.text : '')).filter(Boolean);
    }
  } catch {}
  if (!texts.length && user) texts = [user];
  let title = (texts[0] || '新会话').replace(/\s+/g, ' ').trim();
  if (!title) title = '新会话';
  const max = /[\u4e00-\u9fff]/.test(title) ? 14 : 32;
  if (title.length > max) title = title.slice(0, max);
  return title;
}

function isTitleRequest(messages, sysText) {
  return /Create a concise title for an AI coding-assistant session/i.test(sysText || '') ||
    /Generate the session title from this JSON array/i.test(lastUserText(messages) || '');
}

function sseHeaders(res) {
  res.writeHead(200, {
    'Content-Type': 'text/event-stream; charset=utf-8',
    'Cache-Control': 'no-cache, no-transform',
    'Connection': 'keep-alive',
    'X-Accel-Buffering': 'no'
  });
}

function writeChunk(res, state, delta, finishReason, usage) {
  const payload = {
    id: state.id,
    object: 'chat.completion.chunk',
    created: state.created,
    model: state.model,
    choices: [{ index: 0, delta: delta || {}, finish_reason: finishReason || null }]
  };
  if (usage) payload.usage = usage;
  res.write(`data: ${JSON.stringify(payload)}\n\n`);
}

function completeText(res, state, text, stream) {
  const usage = {
    prompt_tokens: state.promptTokens,
    completion_tokens: Math.max(1, Math.ceil(text.length / 4)),
    total_tokens: state.promptTokens + Math.max(1, Math.ceil(text.length / 4))
  };
  if (!stream) {
    res.writeHead(200, { 'Content-Type': 'application/json; charset=utf-8' });
    res.end(JSON.stringify({
      id: state.id,
      object: 'chat.completion',
      created: state.created,
      model: state.model,
      choices: [{ index: 0, message: { role: 'assistant', content: text }, finish_reason: 'stop' }],
      usage
    }));
    return;
  }
  writeChunk(res, state, { role: 'assistant', content: text }, null);
  writeChunk(res, state, {}, 'stop', usage);
  res.write('data: [DONE]\n\n');
  res.end();
}

const sessionQueues = new Map();
function withSessionLock(key, fn) {
  const prev = sessionQueues.get(key) || Promise.resolve();
  const next = prev.catch(() => {}).then(fn, fn);
  const tail = next.catch(() => {}).finally(() => {
    if (sessionQueues.get(key) === tail) sessionQueues.delete(key);
  });
  sessionQueues.set(key, tail);
  return next;
}

function runPi({ cwd, sessionId, prompt, onDelta }) {
  return new Promise((resolve, reject) => {
    const args = [PI_CLI, '--mode', 'rpc', '--session-id', sessionId];
    log('spawn pi', { node: NODE_BIN, cli: PI_CLI, cwd, sessionId, promptLen: prompt.length });
    let child;
    try {
      child = spawn(NODE_BIN, args, {
        cwd,
        env: {
          ...process.env,
          PI_CODING_AGENT_SESSION_DIR: SESSION_DIR,
          TERM: process.env.TERM || 'xterm-256color',
          LANG: process.env.LANG || 'zh_CN.UTF-8'
        },
        windowsHide: true,
        stdio: ['pipe', 'pipe', 'pipe']
      });
    } catch (err) { reject(err); return; }

    let buffer = '';
    let finalText = '';
    let streamedText = '';
    let settled = false;
    let promptFailed = null;
    let stderr = '';
    let done = false;
    const finish = (err, text) => {
      if (done) return;
      done = true;
      clearTimeout(startTimer);
      try { child.kill(); } catch {}
      if (err) reject(err); else resolve(text);
    };
    const startTimer = setTimeout(() => {
      try { child.stdin.write(JSON.stringify({ id: 'p1', type: 'prompt', message: prompt }) + '\n'); }
      catch (err) { finish(err); }
    }, 120);
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', (d) => { stderr += d; if (stderr.length > 4000) stderr = stderr.slice(-4000); });
    child.on('error', (err) => finish(err));
    child.on('close', (code) => {
      if (!done) {
        if (promptFailed) finish(new Error(promptFailed));
        else if (streamedText || finalText) finish(null, finalText || streamedText);
        else finish(new Error(`Pi 进程退出（code=${code}）${stderr ? '：' + stderr.trim().slice(-500) : ''}`));
      }
    });
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', (chunk) => {
      buffer += chunk;
      let idx;
      while ((idx = buffer.indexOf('\n')) >= 0) {
        let line = buffer.slice(0, idx);
        buffer = buffer.slice(idx + 1);
        if (line.endsWith('\r')) line = line.slice(0, -1);
        if (!line.trim()) continue;
        let rec;
        try { rec = JSON.parse(line); } catch { continue; }
        if (rec.type === 'message_update') {
          const ev = rec.assistantMessageEvent || {};
          if (ev.type === 'text_delta' && typeof ev.delta === 'string' && ev.delta) {
            streamedText += ev.delta;
            try { onDelta(ev.delta); } catch {}
          }
        } else if (rec.type === 'message_end' && rec.message && rec.message.role === 'assistant') {
          const blocks = Array.isArray(rec.message.content) ? rec.message.content : [];
          const text = blocks.filter((b) => b && b.type === 'text' && b.text).map((b) => b.text).join('');
          if (text) finalText = text;
        } else if (rec.type === 'agent_settled') {
          settled = true;
          finish(promptFailed ? new Error(promptFailed) : null, finalText || streamedText || '');
        } else if (rec.type === 'response' && rec.command === 'prompt' && rec.success === false) {
          promptFailed = rec.error || 'Pi prompt 失败';
          if (settled || !streamedText) finish(new Error(promptFailed));
        }
      }
    });
    setTimeout(() => { if (!done && !settled) finish(new Error('Pi 执行超时（10 分钟）')); }, 10 * 60 * 1000);
  });
}

function handleChat(req, res, body) {
  let payload;
  try { payload = JSON.parse(body || '{}'); } catch { res.writeHead(400); res.end('bad json'); return; }
  const messages = Array.isArray(payload.messages) ? payload.messages : [];
  const sys = systemText(messages);
  const stream = payload.stream !== false;
  const model = payload.model || 'pi';
  const state = {
    id: 'chatcmpl-' + crypto.randomBytes(8).toString('hex'),
    created: Math.floor(Date.now() / 1000),
    model,
    promptTokens: Math.max(0, Math.ceil(JSON.stringify(messages).length / 4))
  };

  if (isTitleRequest(messages, sys)) {
    const title = makeTitle(messages);
    if (stream) sseHeaders(res);
    completeText(res, state, title, stream);
    return;
  }

  log('request', { model, stream, count: messages.length, tail: messages.slice(-8).map((m) => ({ role: m && m.role, text: textOf(m && m.content).slice(0, 220) })) });
  const userText = lastUserText(messages);
  if (!userText) {
    const msg = '（没有找到用户消息）';
    if (stream) sseHeaders(res);
    completeText(res, state, msg, stream);
    return;
  }

  const cwd = extractCwd(sys);
  const seed = cwd + '\n' + firstUserText(messages);
  const sessionId = 'shkm-pi-' + crypto.createHash('sha1').update(seed).digest('hex').slice(0, 16);
  const abort = () => { /* request closed; Pi child is cleaned by finish */ };
  res.on('close', abort);

  if (stream) {
    sseHeaders(res);
    writeChunk(res, state, { role: 'assistant', content: '' }, null);
  }
  const ping = setInterval(() => { if (stream && !res.writableEnded) { try { writeChunk(res, state, {}, null); } catch {} } }, 10000);

  withSessionLock(sessionId, async () => {
    try {
      let sentAny = false;
      const text = await runPi({
        cwd,
        sessionId,
        prompt: userText,
        onDelta: (delta) => {
          sentAny = true;
          if (stream && !res.writableEnded) writeChunk(res, state, { content: delta }, null);
        }
      });
      clearInterval(ping);
      if (res.writableEnded) return;
      if (stream) {
        if (!sentAny && text) writeChunk(res, state, { role: 'assistant', content: text }, null);
        writeChunk(res, state, {}, 'stop', {
          prompt_tokens: state.promptTokens,
          completion_tokens: Math.max(1, Math.ceil((text || '').length / 4)),
          total_tokens: state.promptTokens + Math.max(1, Math.ceil((text || '').length / 4))
        });
        res.write('data: [DONE]\n\n');
        res.end();
      } else {
        completeText(res, state, text || '', false);
      }
    } catch (err) {
      clearInterval(ping);
      const msg = 'Pi 执行失败：' + (err && err.message ? err.message : String(err));
      log('pi error', msg);
      if (!res.writableEnded) {
        if (!res.headersSent) {
          if (stream) sseHeaders(res);
          completeText(res, state, msg, stream);
        } else if (stream) {
          writeChunk(res, state, { content: msg }, null);
          writeChunk(res, state, {}, 'stop');
          res.write('data: [DONE]\n\n');
          res.end();
        } else {
          completeText(res, state, msg, false);
        }
      }
    }
  });
}

const server = http.createServer((req, res) => {
  const url = (req.url || '').split('?')[0];
  if (req.method === 'GET' && (url === '/health' || url === '/')) {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ ok: true, service: 'shkmcode-pi-bridge', pi: PI_CLI, node: NODE_BIN }));
    return;
  }
  if (req.method === 'GET' && (url === '/v1/models' || url === '/models')) {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ object: 'list', data: [{ id: 'pi', object: 'model', created: 0, owned_by: 'shkmcode-pi' }] }));
    return;
  }
  if (req.method === 'POST' && (url === '/v1/chat/completions' || url === '/chat/completions')) {
    const chunks = [];
    let size = 0;
    req.on('data', (d) => { size += d.length; if (size <= 60 * 1024 * 1024) chunks.push(d); });
    req.on('end', () => handleChat(req, res, Buffer.concat(chunks).toString('utf8')));
    return;
  }
  res.writeHead(404, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ error: { message: 'Not found' } }));
});

server.on('error', (err) => {
  log('server error', err && err.message);
  process.exit(0);
});
server.listen(PORT, HOST, () => {
  log('listening', { port: PORT, node: NODE_BIN, pi: PI_CLI, appDir: APP_DIR });
});

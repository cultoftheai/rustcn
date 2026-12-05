#!/usr/bin/env node
// Screenshots one shadcn/ui Base UI block preview (https://ui.shadcn.com/preview/base/<block>)
// with headless Google Chrome, in the light or dark theme. The PNG shows the viewport at 2x, like
// a window screenshot of the blocks app on a Retina display.
// Usage: node screenshot-shadcn-block.mjs <block> <light|dark> <out.png> [width height]
//   width, height: the viewport size in CSS pixels, 1440×900 by default
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const [block, mode, out, width = "1440", height = "900"] = process.argv.slice(2);
if (!block || !["light", "dark"].includes(mode) || !out) {
  console.error("usage: node screenshot-shadcn-block.mjs <block> <light|dark> <out.png> [width height]");
  process.exit(1);
}
const chromePath = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
// The preview uses the style of its preset; b2fA is "Nova (Base)": nova, neutral, lucide, Geist.
const url = `https://ui.shadcn.com/preview/base/${block}?preset=b2fA`;

const chrome = spawn(chromePath, [
  "--headless=new",
  "--disable-gpu",
  "--hide-scrollbars",
  "--remote-debugging-port=0",
  `--user-data-dir=${mkdtempSync(join(tmpdir(), "shadcn-block-"))}`,
  "about:blank",
]);
const endpoint = await new Promise((resolve, reject) => {
  let buffer = "";
  chrome.stderr.on("data", (chunk) => {
    buffer += chunk;
    const match = buffer.match(/DevTools listening on (ws:\S+)/);
    if (match) resolve(match[1]);
  });
  chrome.on("exit", () => reject(new Error("Chrome exited before DevTools was ready")));
});

const socket = new WebSocket(endpoint);
await new Promise((resolve) => socket.addEventListener("open", resolve, { once: true }));
let nextId = 0;
const pending = new Map();
const listeners = [];
socket.addEventListener("message", (event) => {
  const message = JSON.parse(event.data);
  if (message.id !== undefined && pending.has(message.id)) {
    const { resolve, reject } = pending.get(message.id);
    pending.delete(message.id);
    message.error ? reject(new Error(message.error.message)) : resolve(message.result);
  } else {
    listeners.forEach((listener) => listener(message));
  }
});
const send = (method, params = {}, sessionId) =>
  new Promise((resolve, reject) => {
    const id = ++nextId;
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params, sessionId }));
  });

try {
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const page = (method, params) => send(method, params, sessionId);
  await page("Page.enable");
  await page("Emulation.setDeviceMetricsOverride", {
    width: Number(width),
    height: Number(height),
    deviceScaleFactor: 2,
    mobile: false,
  });
  await page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: mode }] });
  // next-themes reads the theme from localStorage before it falls back to prefers-color-scheme.
  await page("Page.addScriptToEvaluateOnNewDocument", {
    source: `localStorage.setItem("theme", "${mode}")`,
  });
  const loaded = new Promise((resolve) =>
    listeners.push((message) => message.method === "Page.loadEventFired" && resolve()),
  );
  await page("Page.navigate", { url });
  await loaded;
  await new Promise((resolve) => setTimeout(resolve, 3000));
  const { result } = await page("Runtime.evaluate", {
    returnByValue: true,
    expression: `[document.documentElement.classList.contains("dark"), document.body.classList.contains("style-nova")]`,
  });
  const [dark, nova] = result.value;
  if (dark !== (mode === "dark") || !nova) {
    throw new Error(`the page shows dark=${dark} nova=${nova}, expected the ${mode} nova theme`);
  }

  const { data } = await page("Page.captureScreenshot", { format: "png" });
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, Buffer.from(data, "base64"));
  console.log(out);
} finally {
  socket.close();
  chrome.kill();
}

#!/usr/bin/env node
// Screenshots one shadcn/ui Base UI docs page with headless Google Chrome: one PNG per "## "
// section, from the page title down, in the light or dark theme. Each PNG shows the content
// column only, at 2x.
// Usage: node screenshot-shadcn.mjs <component | ai-<element>> <light|dark> <out-dir>
// Output: <out-dir>/<component>-<mode>-<nn>-<section-id>.png, then the list of the files.
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [component, mode, outDir] = process.argv.slice(2);
if (!component || !["light", "dark"].includes(mode) || !outDir) {
  console.error("usage: node screenshot-shadcn.mjs <component> <light|dark> <out-dir>");
  process.exit(1);
}
const chromePath = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const url = component.startsWith("ai-")
  ? `https://ui.shadcn.com/docs/ai-elements/base/${component.slice(3)}`
  : `https://ui.shadcn.com/docs/components/base/${component}`;
const maxSectionHeight = 2400;

const chrome = spawn(chromePath, [
  "--headless=new",
  "--disable-gpu",
  "--hide-scrollbars",
  "--remote-debugging-port=0",
  `--user-data-dir=${mkdtempSync(join(tmpdir(), "shadcn-shot-"))}`,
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
  await page("Emulation.setDeviceMetricsOverride", { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
  await page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: mode }] });
  const loaded = new Promise((resolve) =>
    listeners.push((message) => message.method === "Page.loadEventFired" && resolve()),
  );
  await page("Page.navigate", { url });
  await loaded;
  await new Promise((resolve) => setTimeout(resolve, 4000));

  const { result } = await page("Runtime.evaluate", {
    returnByValue: true,
    expression: `(() => {
      window.scrollTo(0, 0);
      const top = (element) => element.getBoundingClientRect().top + window.scrollY;
      const title = document.querySelector("h1");
      const headings = [...document.querySelectorAll("h2")].filter((h) => top(h) > top(title));
      const starts = [{ id: "top", y: top(title) - 24 }, ...headings.map((h) => ({ id: h.id || h.textContent.trim().toLowerCase().replace(/\\W+/g, "-"), y: top(h) - 16 }))];
      const end = document.documentElement.scrollHeight;
      const column = (headings[0] ?? title).parentElement.getBoundingClientRect();
      const x = Math.max(column.left - 24, 0);
      const width = column.width + 48;
      return starts.map((start, i) => ({ id: start.id, x, width, y: start.y, height: (starts[i + 1]?.y ?? end) - start.y }));
    })()`,
  });

  mkdirSync(outDir, { recursive: true });
  const files = [];
  for (const [index, section] of result.value.entries()) {
    const height = Math.min(Math.max(section.height, 1), maxSectionHeight);
    const { data } = await page("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: true,
      clip: { x: section.x, y: section.y, width: section.width, height, scale: 2 },
    });
    const file = join(outDir, `${component}-${mode}-${String(index).padStart(2, "0")}-${section.id}.png`);
    writeFileSync(file, Buffer.from(data, "base64"));
    files.push(file);
  }
  console.log(files.join("\n"));
} finally {
  socket.close();
  chrome.kill();
}

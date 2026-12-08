import { chromium } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";

// gizlet-input, which the page loads from /sdk/input/ on its own host: gizlet/device-input's web/src
// (./scripts/dev.sh test-web passes the copy Cargo.lock pins).
const sdk = process.env.GIZLET_INPUT_SDK;
if (!sdk) throw Error("Set GIZLET_INPUT_SDK to gizlet/device-input's web/src, or run ./scripts/dev.sh test-web");

/** A page built for a site without /sdk/ loads gizlet-input from gizlet.io: answered from GIZLET_INPUT_SDK too. */
async function routeSdk(page) {
  await page.route("https://gizlet.io/sdk/input/**", async route => {
    const file = new URL(route.request().url()).pathname.replace(/^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?/, "");
    const body = await readFile(join(sdk, file === "1.js" ? "index.js" : file));
    await route.fulfill({ body, contentType: "text/javascript", headers: { "access-control-allow-origin": "*" } });
  });
}

const types = {
  ".html": "text/html",
  ".css": "text/css",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".data": "application/octet-stream",
};
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const sdkFile = /^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?([\w.-]+\.js)$/.exec(path)?.[1];
  if (sdkFile) {
    try {
      const body = await readFile(join(sdk, sdkFile === "1.js" ? "index.js" : sdkFile));
      response.writeHead(200, { "Content-Type": "text/javascript", "Access-Control-Allow-Origin": "*" });
      return response.end(body);
    } catch {
      return response.writeHead(404).end();
    }
  }
  const name = path === "/little-prince/" ? "index.html" : /^\/little-prince\/([\w.-]+)$/.exec(path)?.[1];
  try {
    if (!name || !types[extname(name)]) throw Error();
    const bytes = await readFile(new URL(`../dist/web/${name}`, import.meta.url));
    response.writeHead(200, { "Content-Type": types[extname(name)], "Access-Control-Allow-Origin": "*" });
    response.end(bytes);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 560, height: 700 }, hasTouch: true, deviceScaleFactor: 2 });
  await page.addInitScript(() => window.addEventListener("gizlet:resize", event => { window.lastScreenResize = event.detail; }));
  await routeSdk(page);
  const errors = [];
  page.on("pageerror", error => { console.error(error.message); errors.push(error.message); });
  page.on("console", message => {
    const text = message.text();
    if (["error", "warning"].includes(message.type())) console.error(text);
    if (text.includes("shader failed to compile")) errors.push(text);
  });
  const address = process.argv[2] ?? `http://127.0.0.1:${server.address().port}/little-prince/`;
  await page.goto(address);
  const screen = name => page.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: 90_000 });
  const press = async (key, hold = 350) => {
    await page.keyboard.down(key);
    await page.waitForTimeout(hold);
    await page.keyboard.up(key);
    await page.waitForTimeout(350);
  };
  await screen("Title");
  await page.locator("canvas").click();
  // Settings from Title -> toggle language -> saved in localStorage and restored after reload.
  await press("KeyP");
  await screen("Settings");
  await press("ArrowRight");
  const savedLanguage = () => page.evaluate(() => localStorage.getItem("io.github.li3g.littleprince.settings.v1")?.match(/^lang (\w+)/m)?.[1]);
  const firstLanguage = await savedLanguage();
  if (!firstLanguage) throw Error("Language change was not saved");
  await page.reload();
  await screen("Title");
  await page.locator("canvas").click();
  await press("KeyP");
  await screen("Settings");
  await press("ArrowRight");
  if (await savedLanguage() === firstLanguage) throw Error("Language was not restored after reload");
  await press("KeyJ");
  await screen("Title");

  const toggle = page.locator("#key-labels");
  await toggle.click();
  await page.locator('[data-button="a"] kbd').waitFor({ state: "visible" });
  if (await page.locator("[data-button] kbd:visible").count() !== 12) throw Error("Missing button labels");
  await press("KeyK");
  await screen("Journeys");
  await press("KeyJ");
  await screen("Title");
  await toggle.press("Enter");
  await page.locator('[data-button="a"] kbd').waitFor({ state: "hidden" });
  await screen("Title");

  for (const [width, height] of [[560, 700], [1200, 450], [784, 980], [390, 720]]) {
    await page.setViewportSize({ width, height });
    await page.waitForFunction(() => {
      const canvas = document.querySelector("canvas");
      const rect = canvas.getBoundingClientRect();
      const display = document.querySelector(".screen").getBoundingClientRect();
      const machine = document.querySelector(".handheld").getBoundingClientRect();
      const viewport = window.gizletViewport;
      const scale = Math.min(innerWidth / 560, innerHeight / 700);
      const near = (actual, expected) => Math.abs(actual - expected) < 1;
      const controlsBelow = [...document.querySelectorAll("button")].every(button => {
        const control = button.getBoundingClientRect();
        return control.top >= display.bottom && control.bottom <= machine.bottom
          && control.left >= machine.left && control.right <= machine.right;
      });
      return machine.height > machine.width && near(machine.width, 560 * scale) && near(machine.height, 700 * scale)
        && near(machine.left, (innerWidth - machine.width) / 2) && near(machine.top, (innerHeight - machine.height) / 2)
        && near(display.width, 512 * scale) && Math.abs(display.width / display.height - 16 / 9) < 0.002 && controlsBelow
        && ["left", "top", "width", "height"].every(edge => near(rect[edge], display[edge]))
        && viewport && window.lastScreenResize === viewport && viewport.width === rect.width && viewport.height === rect.height
        && viewport.aspectRatio === rect.width / rect.height && viewport.pixelRatio === devicePixelRatio
        && viewport.pixelWidth === Math.round(rect.width * devicePixelRatio) && viewport.pixelHeight === Math.round(rect.height * devicePixelRatio)
        && canvas.width === viewport.pixelWidth && canvas.height === viewport.pixelHeight;
    }, null, { timeout: 15_000 });
  }

  const smallA = await page.locator('[data-button="a"]').boundingBox();
  await page.touchscreen.tap(smallA.x + smallA.width / 2, smallA.y - 3);
  await screen("Journeys");
  await page.getByRole("button", { name: "B", exact: true }).click({ delay: 350 });
  await screen("Title");
  await page.setViewportSize({ width: 640, height: 360 });
  const confirm = page.getByRole("button", { name: "A", exact: true });
  await confirm.click({ delay: 350 });
  await screen("Journeys");
  await page.getByRole("button", { name: "B", exact: true }).click({ delay: 350 });
  await screen("Title");

  // Start journey 1, walk and jump on B612, open star chart and journal, then save and return.
  await press("Enter");
  await screen("Journeys");
  await press("Enter");
  await screen("Play");
  console.log("Play");
  await press("ArrowRight", 800);
  await press("Space");
  await press("KeyI");
  await screen("StarMap");
  await press("Enter");
  await screen("Chapter");
  await press("KeyI");
  await screen("Play");
  await press("KeyO");
  await screen("Journal");
  await press("KeyJ");
  await screen("Play");
  await press("KeyP");
  await screen("Pause");
  await press("ArrowUp");
  await press("Enter");
  await screen("Title");
  const savedSlot = await page.evaluate(() => localStorage.getItem("io.github.li3g.littleprince.slot1.v1"));
  if (!savedSlot || !savedSlot.includes("planet b612")) throw Error("Journey 1 was not saved");
  if (errors.length) throw Error(`Page errors: ${errors.join("; ")}`);
  console.log("Played B612, checked the storybook, and saved journey 1");
} finally {
  await browser.close();
  server.close();
}

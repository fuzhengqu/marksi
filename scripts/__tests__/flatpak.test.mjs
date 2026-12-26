import assert from "node:assert/strict";
import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "node:test";
import { checkFlatpak, flatpakPaths, stageFlatpak } from "../flatpak.mjs";

const temporaryDirectories = [];

async function temporaryFolder() {
  const dir = await mkdtemp(join(tmpdir(), "marksi-flatpak-"));
  temporaryDirectories.push(dir);
  return dir;
}

afterEach(async () => {
  await Promise.all(
    temporaryDirectories
      .splice(0)
      .map((dir) => rm(dir, { recursive: true, force: true })),
  );
});

describe("flatpak packaging", () => {
  it("keeps the manifest, desktop entry, and AppStream metadata aligned", async () => {
    const result = await checkFlatpak(".");
    assert.equal(result.appId, "com.marksi.app");
    assert.match(result.version, /^\d+\.\d{2}$/);
    assert.equal(result.paths.binary.endsWith("marksi"), true);
  });

  it("stages the release binary and icons from assets/icons", async () => {
    const root = await temporaryFolder();
    const binary = join(root, "marksi-release");
    const output = join(root, "stage");
    await writeFile(binary, "binary");

    const staged = await stageFlatpak(".", { binary, output });
    assert.equal(await readFile(join(output, "marksi"), "utf8"), "binary");
    assert.equal(staged.icons.length, 4);
    for (const icon of staged.icons) {
      assert.ok((await readFile(icon)).length > 0);
    }
    assert.deepEqual(
      await readFile(join(output, "icons", "256x256.png")),
      await readFile(join("assets", "icons", "128x128@2x.png")),
    );
    assert.deepEqual(
      await readFile(join(output, "icons", "512x512.png")),
      await readFile(join("assets", "icons", "icon.png")),
    );
  });

  it("fails with a cargo build hint when the default binary is missing", async () => {
    const root = await temporaryFolder();
    await assert.rejects(
      () => stageFlatpak(root),
      /cargo build --release/,
    );
  });

  it("rejects metadata whose release version does not match package.json", async () => {
    const root = await temporaryFolder();
    await mkdir(join(root, "flatpak"), { recursive: true });
    const paths = flatpakPaths(root);
    await copyFile("flatpak/com.marksi.app.yml", paths.manifest);
    await copyFile("flatpak/com.marksi.app.desktop", paths.desktop);
    await copyFile("flatpak/com.marksi.app.metainfo.xml", paths.metainfo);
    await writeFile(
      join(root, "package.json"),
      JSON.stringify({ version: "9.9.0" }),
    );
    await assert.rejects(
      () => checkFlatpak(root),
      /AppStream metadata is missing <release version="9\.09"/,
    );
  });
});

import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "node:test";
import {
  normalizeArtifactFiles,
  normalizeArtifactName,
  normalizeMsiArtifacts,
  stripMsiLanguageSuffix,
} from "../artifact-names.mjs";

const temporaryDirectories = [];

async function temporaryBundle() {
  const root = await mkdtemp(join(tmpdir(), "marksi-artifact-names-"));
  temporaryDirectories.push(root);
  return root;
}

afterEach(async () => {
  await Promise.all(
    temporaryDirectories
      .splice(0)
      .map((directory) => rm(directory, { recursive: true, force: true })),
  );
});

describe("stripMsiLanguageSuffix", () => {
  it("removes WiX language tags from MSI names", () => {
    assert.equal(
      stripMsiLanguageSuffix("MarkSI_0.73.0_x64_en-US.msi"),
      "MarkSI_0.73.0_x64.msi",
    );
    assert.equal(
      stripMsiLanguageSuffix("MarkSI_0.73.0_x64_zh-CN.msi"),
      "MarkSI_0.73.0_x64.msi",
    );
    assert.equal(
      stripMsiLanguageSuffix("MarkSI_0.73.0_x64_pt-BR.msi"),
      "MarkSI_0.73.0_x64.msi",
    );
  });

  it("keeps already neutral and unrelated names unchanged", () => {
    assert.equal(
      stripMsiLanguageSuffix("MarkSI_0.73.0_x64.msi"),
      "MarkSI_0.73.0_x64.msi",
    );
    assert.equal(
      stripMsiLanguageSuffix("MarkSI_0.73.0_x64-setup.exe"),
      "MarkSI_0.73.0_x64-setup.exe",
    );
    assert.equal(
      stripMsiLanguageSuffix("custom_build.msi"),
      "custom_build.msi",
    );
  });
});

describe("normalizeArtifactName", () => {
  it("converts technical filenames to two-part versions", () => {
    assert.equal(
      normalizeArtifactName("MarkSI_0.73.0_x64_en-US.msi", "0.73.0", "0.73"),
      "MarkSI_0.73_x64.msi",
    );
    assert.equal(
      normalizeArtifactName("MarkSI_0.73.0_x64-setup.exe", "0.73.0", "0.73"),
      "MarkSI_0.73_x64-setup.exe",
    );
    assert.equal(
      normalizeArtifactName("MarkSI_0.73.0_amd64.deb", "0.73.0", "0.73"),
      "MarkSI_0.73_amd64.deb",
    );
    assert.equal(
      normalizeArtifactName("MarkSI-0.73.0-1.x86_64.rpm", "0.73.0", "0.73"),
      "MarkSI-0.73-1.x86_64.rpm",
    );
    assert.equal(
      normalizeArtifactName("MarkSI_0.73.0_amd64.AppImage", "0.73.0", "0.73"),
      "MarkSI_0.73_amd64.AppImage",
    );
    assert.equal(
      normalizeArtifactName("MarkSI_0.73.0_x86_64.flatpak", "0.73.0", "0.73"),
      "MarkSI_0.73_x86_64.flatpak",
    );
  });

  it("leaves checksums and unrelated files unchanged", () => {
    assert.equal(
      normalizeArtifactName("SHA256SUMS.txt", "0.73.0", "0.73"),
      "SHA256SUMS.txt",
    );
    assert.equal(
      normalizeArtifactName("notes.txt", "0.73.0", "0.73"),
      "notes.txt",
    );
  });
});

describe("normalizeMsiArtifacts", () => {
  it("renames language-suffixed MSI files without changing versions", async () => {
    const root = await temporaryBundle();
    const msi = join(root, "msi");
    await mkdir(msi, { recursive: true });
    await writeFile(join(msi, "MarkSI_0.73.0_x64_en-US.msi"), "msi");
    await writeFile(join(msi, "notes.txt"), "keep");

    const renamed = await normalizeMsiArtifacts(root);
    assert.deepEqual(renamed, [
      {
        from: "MarkSI_0.73.0_x64_en-US.msi",
        to: "MarkSI_0.73.0_x64.msi",
      },
    ]);
    assert.deepEqual((await readdir(msi)).sort(), [
      "MarkSI_0.73.0_x64.msi",
      "notes.txt",
    ]);
  });
});

describe("normalizeArtifactFiles", () => {
  it("normalizes every installer filename recursively and is idempotent", async () => {
    const root = await temporaryBundle();
    await mkdir(join(root, "msi"), { recursive: true });
    await mkdir(join(root, "nsis"), { recursive: true });
    await mkdir(join(root, "deb"), { recursive: true });
    await mkdir(join(root, "rpm"), { recursive: true });
    await mkdir(join(root, "appimage"), { recursive: true });
    await mkdir(join(root, "flatpak"), { recursive: true });
    await writeFile(join(root, "msi", "MarkSI_0.73.0_x64_en-US.msi"), "msi");
    await writeFile(join(root, "nsis", "MarkSI_0.73.0_x64-setup.exe"), "exe");
    await writeFile(join(root, "deb", "MarkSI_0.73.0_amd64.deb"), "deb");
    await writeFile(join(root, "rpm", "MarkSI-0.73.0-1.x86_64.rpm"), "rpm");
    await writeFile(
      join(root, "appimage", "MarkSI_0.73.0_amd64.AppImage"),
      "appimage",
    );
    await writeFile(
      join(root, "flatpak", "MarkSI_0.73.0_x86_64.flatpak"),
      "flatpak",
    );
    await writeFile(join(root, "SHA256SUMS.txt"), "keep");

    const renamed = await normalizeArtifactFiles(root, "0.73.0", "0.73");
    assert.equal(renamed.length, 6);
    assert.deepEqual((await readdir(join(root, "msi"))).sort(), [
      "MarkSI_0.73_x64.msi",
    ]);
    assert.deepEqual((await readdir(join(root, "nsis"))).sort(), [
      "MarkSI_0.73_x64-setup.exe",
    ]);
    assert.deepEqual((await readdir(join(root, "deb"))).sort(), [
      "MarkSI_0.73_amd64.deb",
    ]);
    assert.deepEqual((await readdir(join(root, "rpm"))).sort(), [
      "MarkSI-0.73-1.x86_64.rpm",
    ]);
    assert.deepEqual((await readdir(join(root, "appimage"))).sort(), [
      "MarkSI_0.73_amd64.AppImage",
    ]);
    assert.deepEqual((await readdir(join(root, "flatpak"))).sort(), [
      "MarkSI_0.73_x86_64.flatpak",
    ]);
    assert.deepEqual(
      await normalizeArtifactFiles(root, "0.73.0", "0.73"),
      [],
    );
  });
});

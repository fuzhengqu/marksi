import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "node:test";
import {
  buildChecksums,
  checksumLine,
  collectBundleFiles,
  writeChecksums,
} from "../checksums.mjs";

const temporaryDirectories = [];

async function temporaryFolder() {
  const dir = await mkdtemp(join(tmpdir(), "marksi-checksums-"));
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

describe("release checksums", () => {
  it("finds supported artifacts recursively and ignores other files", async () => {
    const root = await temporaryFolder();
    await mkdir(join(root, "nsis"), { recursive: true });
    await mkdir(join(root, "msi"), { recursive: true });
    await mkdir(join(root, "deb"), { recursive: true });
    await mkdir(join(root, "rpm"), { recursive: true });
    await mkdir(join(root, "flatpak"), { recursive: true });
    await writeFile(join(root, "nsis", "MarkSI-setup.exe"), "setup");
    await writeFile(join(root, "msi", "MarkSI.msi"), "msi");
    await writeFile(join(root, "msi", "notes.txt"), "ignore");
    await writeFile(join(root, "deb", "control.tar.gz"), "staging");
    await writeFile(join(root, "deb", "MarkSI.deb"), "deb");
    await writeFile(join(root, "rpm", "MarkSI.rpm"), "rpm");
    await writeFile(join(root, "flatpak", "MarkSI.flatpak"), "flatpak");
    await writeFile(join(root, "linux.AppImage"), "appimage");

    const files = await collectBundleFiles(root);
    assert.deepEqual(
      files.map((path) => path.split(/[\\/]/).pop()),
      [
        "MarkSI.deb",
        "MarkSI.flatpak",
        "linux.AppImage",
        "MarkSI.msi",
        "MarkSI-setup.exe",
        "MarkSI.rpm",
      ],
    );
  });

  it("writes uppercase SHA256 checksums with forward-slash relative paths", async () => {
    const root = await temporaryFolder();
    await mkdir(join(root, "bundle"), { recursive: true });
    const file = join(root, "bundle", "a.exe");
    await writeFile(file, "hello");

    const line = await checksumLine(file, root);
    assert.equal(
      line,
      "2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824  bundle/a.exe",
    );

    const result = await buildChecksums(root);
    assert.equal(result.files.length, 1);
    assert.match(result.text, /^[0-9A-F]{64}  bundle\/a\.exe\n$/);

    const written = await writeChecksums(root);
    assert.equal(await readFile(written.target, "utf8"), result.text);
  });

  it("fails when no artifacts exist", async () => {
    const root = await temporaryFolder();
    await assert.rejects(
      () => writeChecksums(root),
      /No bundle artifacts found/,
    );
  });
});

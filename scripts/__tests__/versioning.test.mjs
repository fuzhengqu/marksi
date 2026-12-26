import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "node:test";
import {
  bumpAllVersions,
  bumpMetainfo,
  bumpWorkspaceCargoLock,
  bumpWorkspaceCargoToml,
  targetArgument,
} from "../bump-version.mjs";
import {
  nextReleaseVersion,
  parseSemver,
  productVersion,
  releaseTag,
  versionCodeFor,
} from "../versioning.mjs";

const temporaryDirectories = [];

async function makeTempDir() {
  const dir = await mkdtemp(join(tmpdir(), "marksi-versioning-"));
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

describe("productVersion", () => {
  it("maps technical versions to two-part product names", () => {
    assert.equal(productVersion("0.1.0"), "0.01");
    assert.equal(productVersion("0.61.0"), "0.61");
    assert.equal(productVersion("0.73.0"), "0.73");
    assert.equal(productVersion("1.0.0"), "1.00");
    assert.equal(productVersion("1.1.0"), "1.01");
    assert.equal(productVersion("1.10.0"), "1.10");
  });

  it("rejects 0.100-style versions", () => {
    assert.throws(() => productVersion("0.100.0"), /1\.0\.0/);
  });
});

describe("versionCodeFor", () => {
  it("increases monotonically across normal and milestone releases", () => {
    assert.equal(versionCodeFor("0.1.0"), 1);
    assert.equal(versionCodeFor("0.9.0"), 9);
    assert.equal(versionCodeFor("0.10.0"), 10);
    assert.equal(versionCodeFor("0.72.0"), 72);
    assert.equal(versionCodeFor("0.73.0"), 73);
    assert.equal(versionCodeFor("0.99.0"), 99);
    assert.equal(versionCodeFor("1.0.0"), 100);
    assert.equal(versionCodeFor("1.1.0"), 101);
    assert.equal(versionCodeFor("1.99.0"), 199);
  });

  it("rejects 0.100-style versions", () => {
    assert.throws(() => versionCodeFor("0.100.0"), /1\.0\.0/);
  });
});

describe("releaseTag", () => {
  it("uses the two-part product version", () => {
    assert.equal(releaseTag("0.73.0"), "v0.73");
    assert.equal(releaseTag("1.0.0"), "v1.00");
  });
});

describe("nextReleaseVersion", () => {
  it("adds one minor step by default", () => {
    assert.equal(nextReleaseVersion("0.72.0"), "0.73.0");
    assert.equal(nextReleaseVersion("1.0.0"), "1.1.0");
  });

  it("moves 0.99.0 directly to 1.0.0", () => {
    assert.equal(nextReleaseVersion("0.99.0"), "1.0.0");
  });

  it("supports explicit milestone jumps in two- or three-part form", () => {
    assert.equal(nextReleaseVersion("0.72.0", "0.80"), "0.80.0");
    assert.equal(nextReleaseVersion("0.20.0", "1.0.0"), "1.0.0");
  });

  it("rejects 0.100.0, patch releases, and non-increasing targets", () => {
    assert.throws(() => nextReleaseVersion("0.99.0", "0.100.0"), /1\.0\.0/);
    assert.throws(() => nextReleaseVersion("0.72.0", "0.72.1"), /\.0/);
    assert.throws(() => nextReleaseVersion("0.72.1"), /\.0/);
    assert.throws(() => nextReleaseVersion("0.72.0", "0.72"), /increase/);
  });
});

describe("parseSemver", () => {
  it("parses valid three-part versions and rejects invalid inputs", () => {
    assert.deepEqual(parseSemver("1.2.3"), { major: 1, minor: 2, patch: 3 });
    assert.throws(() => parseSemver("0.72"), /three-part/);
    assert.throws(() => parseSemver("v0.72.0"), /three-part/);
  });
});

describe("bump-version helpers", () => {
  it("parses --to CLI flags", () => {
    assert.equal(targetArgument([]), null);
    assert.equal(targetArgument(["--to", "0.75.0"]), "0.75.0");
    assert.equal(targetArgument(["--to=1.0"]), "1.0");
    assert.throws(() => targetArgument(["--to="]), /requires a version/);
    assert.throws(() => targetArgument(["--unknown"]), /Unknown version argument/);
  });

  it("updates [workspace.package] version in root Cargo.toml", () => {
    const toml = [
      "[workspace]",
      'members = ["crates/marksi-core"]',
      "",
      "[workspace.package]",
      'version = "0.72.0"',
      'edition = "2021"',
      "",
      "[workspace.dependencies]",
      'serde = { version = "1.0" }',
    ].join("\n");
    const bumped = bumpWorkspaceCargoToml(toml, "0.73.0", "0.72.0");
    assert.match(bumped, /\[workspace\.package\]\nversion = "0\.73\.0"/);
    assert.match(bumped, /serde = \{ version = "1\.0" \}/);
    assert.throws(
      () => bumpWorkspaceCargoToml(toml, "0.73.0", "0.71.0"),
      /does not match/,
    );
  });

  it("updates all three workspace crates in root Cargo.lock", () => {
    const lock = [
      "[[package]]",
      'name = "marksi"',
      'version = "0.72.0"',
      "",
      "[[package]]",
      'name = "marksi-core"',
      'version = "0.72.0"',
      "",
      "[[package]]",
      'name = "marksi-render"',
      'version = "0.72.0"',
      "",
      "[[package]]",
      'name = "serde"',
      'version = "1.0.219"',
    ].join("\n");
    const bumped = bumpWorkspaceCargoLock(lock, "0.73.0", "0.72.0");
    assert.match(bumped, /name = "marksi"\nversion = "0\.73\.0"/);
    assert.match(bumped, /name = "marksi-core"\nversion = "0\.73\.0"/);
    assert.match(bumped, /name = "marksi-render"\nversion = "0\.73\.0"/);
    assert.match(bumped, /name = "serde"\nversion = "1\.0\.219"/);
  });

  it("updates the AppStream release tag", () => {
    const xml = '<releases>\n  <release version="0.72" date="2026-11-15"/>\n</releases>';
    const bumped = bumpMetainfo(xml, "0.73", "2026-12-26");
    assert.match(bumped, /<release version="0\.73" date="2026-12-26"\/>/);
  });

  it("bumps all workspace version files atomically in an isolated workspace", async () => {
    const root = await makeTempDir();
    await mkdir(join(root, "flatpak"), { recursive: true });
    await writeFile(
      join(root, "package.json"),
      JSON.stringify({ name: "marksi", version: "0.72.0", versionCode: 72 }, null, 2),
    );
    await writeFile(
      join(root, "package-lock.json"),
      JSON.stringify(
        {
          name: "marksi",
          version: "0.72.0",
          lockfileVersion: 3,
          packages: { "": { name: "marksi", version: "0.72.0", license: "MIT" } },
        },
        null,
        2,
      ),
    );
    await writeFile(
      join(root, "Cargo.toml"),
      '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "0.72.0"\n',
    );
    await writeFile(
      join(root, "Cargo.lock"),
      [
        '[[package]]\nname = "marksi"\nversion = "0.72.0"',
        '[[package]]\nname = "marksi-core"\nversion = "0.72.0"',
        '[[package]]\nname = "marksi-render"\nversion = "0.72.0"',
      ].join("\n\n") + "\n",
    );
    await writeFile(
      join(root, "flatpak", "com.marksi.app.metainfo.xml"),
      '<component><releases><release version="0.72" date="2026-11-15"/></releases></component>\n',
    );

    const result = bumpAllVersions(root);
    assert.deepEqual(result, {
      current: "0.72.0",
      next: "0.73.0",
      display: "0.73",
      nextCode: 73,
    });

    const pkg = JSON.parse(await readFile(join(root, "package.json"), "utf8"));
    const pkgLock = JSON.parse(await readFile(join(root, "package-lock.json"), "utf8"));
    const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
    const cargoLock = await readFile(join(root, "Cargo.lock"), "utf8");
    const metainfo = await readFile(
      join(root, "flatpak", "com.marksi.app.metainfo.xml"),
      "utf8",
    );

    assert.equal(pkg.version, "0.73.0");
    assert.equal(pkg.versionCode, 73);
    assert.equal(pkgLock.version, "0.73.0");
    assert.equal(pkgLock.packages[""].version, "0.73.0");
    assert.match(cargo, /version = "0\.73\.0"/);
    assert.equal((cargoLock.match(/version = "0\.73\.0"/g) ?? []).length, 3);
    assert.match(metainfo, /<release version="0\.73" date="\d{4}-\d{2}-\d{2}"\/>/);
  });
});

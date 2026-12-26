import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import {
  nextReleaseVersion,
  productVersion,
  versionCodeFor,
} from "./versioning.mjs";

export const WORKSPACE_CRATES = ["marksi", "marksi-core", "marksi-render"];

const WORKSPACE_VERSION_PATTERN =
  /(\[workspace\.package\](?:\r?\n(?!\[)[^\r\n]*)*?\r?\nversion = )"([^"]+)"/;

export function targetArgument(args) {
  let target = null;
  for (let index = 0; index < args.length; index += 1) {
    const argument = args[index];
    if (argument === "--to") {
      target = args[index + 1];
      index += 1;
      continue;
    }
    if (argument.startsWith("--to=")) {
      target = argument.slice("--to=".length);
      continue;
    }
    throw new Error(`Unknown version argument: ${argument}`);
  }
  if (target === "") {
    throw new Error("--to requires a version");
  }
  return target;
}

export function bumpWorkspaceCargoToml(cargoToml, next, expectedCurrent = null) {
  const match = WORKSPACE_VERSION_PATTERN.exec(cargoToml);
  if (!match) {
    throw new Error("Could not find [workspace.package] version in Cargo.toml");
  }
  if (expectedCurrent !== null && match[2] !== expectedCurrent) {
    throw new Error(
      `Cargo.toml workspace version ${match[2]} does not match ${expectedCurrent}`,
    );
  }
  return cargoToml.replace(WORKSPACE_VERSION_PATTERN, `$1"${next}"`);
}

export function bumpWorkspaceCargoLock(cargoLock, next, expectedCurrent = null) {
  let updated = cargoLock;
  for (const crate of WORKSPACE_CRATES) {
    const pattern = new RegExp(
      `(\\[\\[package\\]\\]\\r?\\nname = "${crate}"\\r?\\nversion = )"([^"]+)"`,
    );
    const match = pattern.exec(updated);
    if (!match) {
      throw new Error(`Could not find the ${crate} package in Cargo.lock`);
    }
    if (expectedCurrent !== null && match[2] !== expectedCurrent) {
      throw new Error(
        `Cargo.lock ${crate} version ${match[2]} does not match ${expectedCurrent}`,
      );
    }
    updated = updated.replace(pattern, `$1"${next}"`);
  }
  return updated;
}

export function bumpMetainfo(metainfo, display, date = new Date().toISOString().slice(0, 10)) {
  const releasePattern = /<release version="[^"]+" date="[^"]+"\/>/;
  if (!releasePattern.test(metainfo)) {
    throw new Error("Could not find the latest release in the AppStream metadata");
  }
  return metainfo.replace(
    releasePattern,
    `<release version="${display}" date="${date}"/>`,
  );
}

export function bumpAllVersions(root = ".", args = []) {
  const packagePath = resolve(root, "package.json");
  const packageLockPath = resolve(root, "package-lock.json");
  const cargoPath = resolve(root, "Cargo.toml");
  const cargoLockPath = resolve(root, "Cargo.lock");
  const metainfoPath = resolve(root, "flatpak/com.marksi.app.metainfo.xml");

  const packageJson = JSON.parse(readFileSync(packagePath, "utf8"));
  const current = packageJson.version;
  const currentCode =
    packageJson.versionCode === undefined
      ? versionCodeFor(current)
      : Number(packageJson.versionCode);
  if (!Number.isInteger(currentCode) || currentCode !== versionCodeFor(current)) {
    throw new Error(
      `package.json versionCode ${packageJson.versionCode} does not match ${versionCodeFor(current)}`,
    );
  }

  const next = nextReleaseVersion(current, targetArgument(args));
  const nextCode = versionCodeFor(next);
  if (nextCode <= currentCode) {
    throw new Error(`versionCode must increase: ${currentCode} -> ${nextCode}`);
  }
  const display = productVersion(next);

  const packageLock = JSON.parse(readFileSync(packageLockPath, "utf8"));
  if (
    packageLock.version !== current ||
    packageLock.packages?.[""]?.version !== current
  ) {
    throw new Error("package-lock.json version does not match package.json");
  }

  const nextCargoToml = bumpWorkspaceCargoToml(
    readFileSync(cargoPath, "utf8"),
    next,
    current,
  );
  const nextCargoLock = bumpWorkspaceCargoLock(
    readFileSync(cargoLockPath, "utf8"),
    next,
    current,
  );
  const nextMetainfo = bumpMetainfo(readFileSync(metainfoPath, "utf8"), display);

  packageJson.version = next;
  packageJson.versionCode = nextCode;
  packageLock.version = next;
  packageLock.packages[""].version = next;

  writeFileSync(packagePath, `${JSON.stringify(packageJson, null, 2)}\n`);
  writeFileSync(packageLockPath, `${JSON.stringify(packageLock, null, 2)}\n`);
  writeFileSync(cargoPath, nextCargoToml);
  writeFileSync(cargoLockPath, nextCargoLock);
  writeFileSync(metainfoPath, nextMetainfo);

  return { current, next, display, nextCode };
}

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(resolve(process.argv[1])).href
) {
  const { current, next, display, nextCode } = bumpAllVersions(
    ".",
    process.argv.slice(2),
  );
  console.log(
    `Version bumped ${current} -> ${next} (versionName ${display}, versionCode ${nextCode}).`,
  );
}

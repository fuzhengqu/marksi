import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "node:test";
import {
  buildLicenseCatalog,
  cargoSourceFolders,
  collectNpmPackages,
  copyrightLines,
  detectLicenseIds,
  indexCargoSourceFolders,
  isCopyrightNotice,
  licenseBody,
  licenseComponents,
  normalizeLicenseExpression,
  parseCargoTree,
  renderNotices,
} from "../notices.mjs";

const temporaryDirectories = [];

async function makeTempDir() {
  const dir = await mkdtemp(join(tmpdir(), "marksi-notices-"));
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

const MIT_TEXT = `MIT License

Copyright (c) 2024 Example Authors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction.
`;

const APACHE_TEXT = `Apache License
Version 2.0, January 2004

"Licensor" shall mean the copyright owner or entity authorized by
the copyright owner that is granting the License.

2. Grant of Copyright License. Subject to the terms and conditions of
this License, each Contributor hereby grants to You a perpetual license.

Copyright [yyyy] [name of copyright owner]
`;

describe("third-party notice helpers", () => {
  it("normalizes legacy license separators", () => {
    assert.equal(
      normalizeLicenseExpression("(MPL-2.0 OR Apache-2.0)"),
      "MPL-2.0 OR Apache-2.0",
    );
    assert.deepEqual(licenseComponents("MIT/Apache-2.0"), [
      "MIT",
      "Apache-2.0",
    ]);
    assert.deepEqual(
      licenseComponents("(Apache-2.0 OR MIT) AND BSD-3-Clause"),
      ["Apache-2.0", "MIT", "BSD-3-Clause"],
    );
  });

  it("extracts only real copyright notices", () => {
    assert.deepEqual(copyrightLines(MIT_TEXT), [
      "Copyright (c) 2024 Example Authors",
    ]);
    assert.deepEqual(copyrightLines(APACHE_TEXT), []);
    assert.equal(isCopyrightNotice("(c) 2020 Some Holder"), true);
    assert.equal(isCopyrightNotice("(c) You must retain the notice"), false);
    assert.equal(isCopyrightNotice("copyright notice that is included"), false);
    assert.equal(
      isCopyrightNotice("Copyright [yyyy] [name of copyright owner]"),
      false,
    );
  });

  it("removes the notice but keeps the license body intact", () => {
    const mit = licenseBody(MIT_TEXT);
    assert.equal(mit.includes("Copyright (c) 2024"), false);
    assert.equal(mit.includes("Permission is hereby granted"), true);

    const apache = licenseBody(APACHE_TEXT);
    assert.equal(
      apache.includes("copyright owner or entity authorized by"),
      true,
    );
    assert.equal(apache.includes("Grant of Copyright License"), true);
    assert.equal(
      apache.includes("Copyright [yyyy] [name of copyright owner]"),
      true,
    );
    assert.equal(
      licenseBody("line with spaces  \nnext\t\n"),
      "line with spaces\nnext",
    );
  });

  it("detects common license families", () => {
    assert.deepEqual(detectLicenseIds(MIT_TEXT), ["MIT"]);
    assert.deepEqual(detectLicenseIds(APACHE_TEXT), ["Apache-2.0"]);
    assert.deepEqual(
      detectLicenseIds(
        "Redistribution and use in source and binary forms, with or without modification, are permitted. Neither the name of the copyright holder nor the names of its contributors may be used.",
      ),
      ["BSD-3-Clause"],
    );
  });

  it("deduplicates shared license bodies", () => {
    const packages = [
      {
        ecosystem: "npm",
        name: "alpha",
        version: "1.0.0",
        license: "MIT",
        texts: [{ file: "LICENSE", text: MIT_TEXT }],
      },
      {
        ecosystem: "npm",
        name: "beta",
        version: "2.0.0",
        license: "MIT",
        texts: [
          {
            file: "LICENSE",
            text: MIT_TEXT.replace("Example Authors", "Beta Authors"),
          },
        ],
      },
      {
        ecosystem: "cargo",
        name: "gamma",
        version: "3.0.0",
        license: "Apache-2.0",
        texts: [{ file: "LICENSE", text: APACHE_TEXT }],
      },
    ];
    const catalog = buildLicenseCatalog(packages);
    assert.equal(catalog.length, 2);
    assert.deepEqual(packages[0].licenseIds, packages[1].licenseIds);
    assert.deepEqual(packages[0].copyrights, [
      "Copyright (c) 2024 Example Authors",
    ]);
    assert.deepEqual(packages[1].copyrights, [
      "Copyright (c) 2024 Beta Authors",
    ]);
    assert.equal(packages[2].licenseIds.length, 1);
  });

  it("parses workspace cargo tree output deterministically and skips all workspace crates", () => {
    const parsed = parseCargoTree(
      [
        "marksi v0.73.0 (/workspace/crates/marksi-app)|MIT",
        "marksi-core v0.73.0 (/workspace/crates/marksi-core)|MIT",
        "marksi-render v0.73.0 (/workspace/crates/marksi-render) (*)|MIT",
        "gpui v0.3.0 (/workspace/vendor/gpui)|Apache-2.0",
        "serde v1.0.219|MIT OR Apache-2.0",
        "serde v1.0.219 (*)|MIT OR Apache-2.0",
        "ureq v3.6.0|MIT OR Apache-2.0",
      ].join("\n"),
    );
    assert.deepEqual(parsed, [
      { name: "gpui", version: "0.3.0", license: "Apache-2.0" },
      { name: "serde", version: "1.0.219", license: "MIT OR Apache-2.0" },
      { name: "ureq", version: "3.6.0", license: "MIT OR Apache-2.0" },
    ]);
  });

  it("discovers Cargo source folders from vendor, CARGO_HOME, and Windows ProgramFiles", async () => {
    const root = await makeTempDir();
    const cargoHome = join(root, "cargo-home");
    const programFiles = join(root, "ProgramFiles");
    const fakeHome = join(root, "home");

    await mkdir(join(root, "vendor", "gpui"), { recursive: true });
    await mkdir(
      join(cargoHome, "registry", "src", "index.crates.io-1", "serde-1.0.219"),
      { recursive: true },
    );
    await mkdir(
      join(
        programFiles,
        "Rust",
        "registry",
        "src",
        "index.crates.io-1",
        "ureq-3.6.0",
      ),
      { recursive: true },
    );

    const folders = await cargoSourceFolders(root, {
      env: { CARGO_HOME: cargoHome, ProgramFiles: programFiles },
      platform: "win32",
      home: fakeHome,
    });
    const indexed = indexCargoSourceFolders(folders);

    assert.equal(indexed.get("gpui"), join(root, "vendor", "gpui"));
    assert.equal(
      indexed.get("serde-1.0.219"),
      join(cargoHome, "registry", "src", "index.crates.io-1", "serde-1.0.219"),
    );
    assert.equal(
      indexed.get("ureq-3.6.0"),
      join(
        programFiles,
        "Rust",
        "registry",
        "src",
        "index.crates.io-1",
        "ureq-3.6.0",
      ),
    );
  });

  it("returns zero npm packages for a dependency-free package-lock.json", async () => {
    const root = await makeTempDir();
    await writeFile(
      join(root, "package-lock.json"),
      JSON.stringify({
        name: "marksi",
        version: "0.73.0",
        lockfileVersion: 3,
        packages: { "": { name: "marksi", version: "0.73.0", license: "MIT" } },
      }),
    );
    assert.deepEqual(await collectNpmPackages(root), []);
  });

  it("renders package tables, ureq native TLS disclaimer, license texts, and missing files", () => {
    const packages = [
      {
        ecosystem: "cargo",
        name: "ureq",
        version: "3.6.0",
        license: "MIT",
        texts: [{ file: "LICENSE", text: MIT_TEXT }],
      },
      {
        ecosystem: "cargo",
        name: "missing",
        version: "0.1.0",
        license: "UNKNOWN",
        texts: [],
      },
    ];
    const licenses = buildLicenseCatalog(packages);
    const text = renderNotices({
      target: "x86_64-pc-windows-msvc",
      npm: [],
      rust: packages,
      licenses,
      version: "0.73.0",
    });
    assert.equal(text.includes("# Third-party notices"), true);
    assert.equal(text.includes("npm production packages: 0"), true);
    assert.equal(text.includes("Rust crates for this target: 2"), true);
    assert.equal(text.includes("| ureq | 3.6.0 | MIT |"), true);
    assert.equal(text.includes("pure-Rust `ureq`"), true);
    assert.equal(text.includes("native"), true);
    assert.equal(text.includes("WinHTTP"), false);
    assert.equal(text.includes("system curl"), false);
    assert.equal(text.includes("Permission is hereby granted"), true);
    assert.equal(text.includes("Packages without a cached license file"), true);
    assert.equal(text.includes("cargo missing@0.1.0 (UNKNOWN)"), true);
  });
});

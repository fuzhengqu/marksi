import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { describe, it } from "node:test";

const wixSource = new URL(
  "../../packaging/windows/wix/marksi.wxs",
  import.meta.url,
);

describe("Windows WiX installer source", () => {
  it("registers each ProgId shell verb once to avoid duplicate Registry rows", async () => {
    const source = await readFile(wixSource, "utf8");
    const verbs = source.match(/<Verb\b[^>]*\bId="open"/g) ?? [];
    assert.equal(verbs.length, 1);
    const extensions = source.match(/<Extension\b/g) ?? [];
    assert.equal(extensions.length, 7);
  });
});

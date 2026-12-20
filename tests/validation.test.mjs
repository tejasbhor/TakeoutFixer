import { test } from "node:test";
import assert from "node:assert/strict";
import { validationStep } from "../src/lib/validation.ts";

const valid = { path: "photos.zip", isValid: true };
const base = { archives: [valid], warnings: [], hasErrors: false };
const warning = { kind: "lowDiskSpace", message: "Low disk space" };

test("a valid archive or extracted folder advances", () => {
  assert.equal(validationStep(base).kind, "ready");
  assert.equal(validationStep({ ...base, archives: [{ path: "/photos", isValid: true }] }).kind, "ready");
});
test("low disk space alone still offers a choice", () => {
  assert.equal(validationStep({ ...base, warnings: [warning] }).kind, "warning");
});
test("errors take priority over warnings", () => {
  assert.equal(validationStep({ ...base, hasErrors: true, warnings: [warning] }).kind, "error");
});
test("an invalid segment blocks the batch even if the backend only warns", () => {
  for (const path of ["C:\\private\\part2.zip", "/private/part2.zip"]) {
    const step = validationStep({ ...base, archives: [valid, { path, isValid: false }],
      warnings: [{ kind: "corruptArchive", message: "CRC failed" }] });
    assert.equal(step.kind, "error");
    assert.match(step.message, /^part2\.zip/);
    assert.doesNotMatch(step.message, /private/);
  }
});
test("an empty scan cannot proceed", () => {
  assert.equal(validationStep({ ...base, archives: [] }).kind, "error");
});

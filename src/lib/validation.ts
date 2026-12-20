import type { ValidationResult } from "../types";

export function validationStep(result: ValidationResult) {
  // CRC failures arrive as warnings with isValid=false, even when hasErrors is false.
  const invalid = result.archives.find(archive => !archive.isValid);
  if (invalid || result.hasErrors || result.archives.length === 0) {
    const name = invalid?.path.split(/[\\/]/).pop();
    const message = name
      ? name + " could not be validated. Check the file or download it again."
      : "Select a valid Takeout ZIP file or an extracted folder.";
    return { kind: "error", message } as const;
  }
  return { kind: result.warnings.length ? "warning" : "ready" } as const;
}

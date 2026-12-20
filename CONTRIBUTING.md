# Contributing to TakeoutFixer

## Reproduce the problem

Use copies of synthetic photos with known timestamps and matching JSON sidecars. Keep the output directory separate. Leave personal photos, location data and original archives out of bug reports.

## Check the change

Run `npm ci`, then `npm run build`. With Node 24 or later run `node --test tests/validation.test.mjs`. For native changes run `cargo test --manifest-path src-tauri/Cargo.toml` with the Tauri prerequisites installed. Compare input and output counts and dates on a small sample, including an invalid ZIP. Record which operating systems you tried.

## Open a pull request

Keep each change focused on one outcome. Fold temporary logging and retry commits into the change before review. Keep independent fixes separate.

Give the commit a short action title such as **Stop the import when a selected archive is missing**. Explain why the old behavior caused problems and how you verified the change. Include any checks you could not run.

Remove credentials and identifying data from examples, screenshots and logs. Report suspected secrets privately to the maintainer.

# Publishing doko-dot binaries

1. On a release branch, update the package version in `Cargo.toml`. Run
   `cargo check` to update `Cargo.lock`, review the diff, and commit both files.
2. After the workflow is on the default branch, open **Actions → Release binaries
   → Run workflow** and select the release branch. A manual run only creates
   workflow artifacts. Download the artifacts, extract the inner archives,
   and test startup, answering, resizing, and quitting on each supported platform.
   The Apple silicon binary is cross-compiled on the Intel macOS runner, which
   cannot run it, so this manual test is its only check before release.
3. Merge the release PR after CI passes. Check the push run on `main` and
   confirm the commit you want to tag.
4. In **Releases → Draft a new release**, create a tag matching the package
   version (for example, `0.3.0`) at that commit. Review the notes and publish.
   Publishing triggers a fresh build from the tag. The release is visible
   before its binaries are attached.
5. Check **Actions → Release binaries**. Once all four builds succeed, the
   publish job uploads three tarballs, one Windows ZIP, and `SHA256SUMS`.
   Verify the five assets on the release page and compare the downloaded
   archive hashes against the checksum file.

If a build fails, inspect the job log and rerun failed jobs for transient
errors. The upload step does not overwrite existing assets. Check for partial
uploads before retrying. If the tagged code needs a fix, publish a new patch
version instead of moving an existing release tag.

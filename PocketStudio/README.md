# Horizon Studio 0.4.1 · iOS 16 test build

In the existing Luros `Projects/PocketStudio` directory run `STUDIO_CLANG="$(command -v clang)" python3 -I Horizon030.zip studio`. The output replaces HorizonStudio.ipa, not StudioDemo. Export unsaved editor text before updating.

- Local: `lưu`, `thống kê`, `build`, `actions`. Local compilation needs access to the original Luros SDK, Python and Clang. Terminal fallback: export `.m`, place it at `StudioDemo/main.m` (back up any existing file), run the same command with `demo` instead of `studio`.
- AI: enter a trusted HTTPS Chat Completions endpoint, model and provider key in the app. This is not Arena login. Requests include up to six previous successful exchanges, including attachments. New chat clears history. Switch to Local to discard credentials. Review drafts before sending. Replies are text only.
- Clipboard plugins are declarative JSON prompt packs. Example: `{"UIKit":"Kiểm tra Auto Layout và Dynamic Type trong đoạn mã này."}`. Reimport replaces matching names. Review and Debug are reserved. Removing packs leaves built-ins intact.
- Build → cloud dispatches an existing GitHub workflow supporting workflow_dispatch with default inputs (Starling ios.yml: deliver=true, edition=shared-worlds-mods) at a named branch/tag. Use a fine-grained token scoped to the intended repo with Actions write. No local edits are uploaded. Verify the ref and workflow before accepting; it may use CI minutes and repository secrets.

Kho lệnh: search without accents or tap any row (always local routing, even in AI mode). In Local, type a row title. Check FPS by keeping the app visible for five seconds: CADisplayLink samples callback frequency, not rendered frames in another process. For IPA handoff use a trusted direct HTTPS .ipa URL or import a file. The ZIP prefix check does not verify authenticity. Save temporary downloads via the share sheet. GitHub Actions artifacts must be downloaded while signed in and extracted first.

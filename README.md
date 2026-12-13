# Dicto

Offline speech-to-text for Linux, macOS and Windows. Press a shortcut, speak, and the text is typed into the app you are using. Audio never leaves your computer.

Dicto is a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais and contributors (MIT). It follows Handy closely and adds what its maintainer needs day to day. It is not affiliated with or endorsed by the Handy project, and it uses its own name, icons and colors, as Handy asks of forks.

## What Dicto adds

- A **Paste Last Transcript** shortcut (Settings → General; default `Ctrl+Alt+Shift+V`, `Option+Shift+V` on macOS), for when the text went to the wrong window.
- `--paste-last-transcript` and `--copy-last-transcript` flags, to bind in your desktop's own shortcut settings.
- Settings → Models pins the three best models for your languages at the top: the recommended one, the faster one, and the best value after them, downloaded or not.
- The log records how long the model spent encoding and decoding each dictation, so a slow one can be explained.
- `examples/replay.rs`, which runs saved recordings through a model offline, to measure a slow case.
- Updates come from this repository's releases, signed with Dicto's own key.

## Install

Download the file for your system from [Releases](https://github.com/Dotims/dicto/releases). The builds are not code-signed, so each system warns once:

- **Linux**: the AppImage (`chmod +x Dicto_*.AppImage`, then run it), the `.deb` (`sudo apt install ./Dicto_*.deb`) or the `.rpm` (`sudo dnf install --nogpgcheck ./Dicto-*.rpm`; the package is unsigned).
- **macOS** (Apple Silicon `aarch64`, Intel `x64`): open the `.dmg` and drag Dicto to Applications. The app is not notarized, so run `xattr -dr com.apple.quarantine /Applications/Dicto.app` once, or allow it in System Settings → Privacy & Security. Grant Microphone and Accessibility when asked.
- **Windows**: run `Dicto_*_x64-setup.exe`. If SmartScreen stops it, choose More info → Run anyway.

Dicto keeps its settings and history apart from Handy's (`~/.local/share/io.github.dotims.dicto/` on Linux, `~/Library/Application Support/io.github.dotims.dicto/` on macOS, `%APPDATA%\io.github.dotims.dicto\` on Windows), so both can be installed side by side.

## Using it

- **Shortcut**: `Ctrl+Alt+Space` on Linux, `Ctrl+Space` on Windows, `Option+Space` on macOS. Change it in Settings → General.
- **Shortcut Behavior**: Hold records while you hold the key, Toggle starts on one press and stops on the next, Auto does both.
- **Languages**: pick the languages you dictate in during setup or in Settings → General → Languages; the tray menu switches the dictation language.
- **Last transcript**: tray menu → Copy Last Transcript, the Paste Last Transcript shortcut, or Settings → History.
- **Tray**: Dicto lives in the system tray (the menu bar on macOS). Closing the window keeps it running.

### Models for Polish and English

Dicto downloads models on first run and suggests one for your languages. The figures below come from Handy's model catalog: word error rate on the FLEURS test set (lower is better) and the time to transcribe a 30-second dictation on a Ryzen 7 4750U laptop, on its integrated GPU and on its CPU.

| Model                    | Polish | English | Download | 30 s dictation, GPU / CPU |
| ------------------------ | ------ | ------- | -------- | ------------------------- |
| Cohere Transcribe 2      | 3.7%   | 3.3%    | 2.4 GB   | 3.2 s / 5.9 s             |
| Whisper Large v3         | 4.7%   | 4.0%    | 1.7 GB   | 15.0 s / 30.9 s           |
| Whisper Large v3 Turbo   | 5.8%   | 4.4%    | 0.9 GB   | 9.7 s / 21.0 s            |
| Parakeet Ultra           | 6.2%   | 4.3%    | 0.7 GB   | 1.3 s / 2.3 s             |
| Cohere Transcribe 2 Nano | 6.3%   | 4.0%    | 0.5 GB   | 1.0 s / 1.6 s             |
| Canary 1B v2             | 6.9%   | 4.5%    | 1.1 GB   | 2.1 s / 3.6 s             |
| Parakeet TDT 0.6B v3     | 7.4%   | 4.8%    | 0.7 GB   | 1.2 s / 2.2 s             |

Cohere Transcribe 2 is the most accurate when you have a GPU. Cohere Transcribe 2 Nano is the pick for a laptop or a MacBook: nearly instant on a CPU, and it does not compete with games or video calls for the GPU.

### Command line

```bash
dicto --toggle-transcription    # Start or stop recording (starts Dicto if it isn't running)
dicto --toggle-post-process     # The same, with AI post-processing
dicto --cancel                  # Cancel the current recording
dicto --paste-last-transcript   # Paste the latest transcript into the focused app
dicto --copy-last-transcript    # Copy the latest transcript to the clipboard
dicto --start-hidden            # Start without the main window
dicto --no-tray                 # Start without the tray icon
dicto --debug                   # Verbose logging
```

Given while Dicto runs, a flag goes to the running copy. On macOS call the binary inside the bundle: `/Applications/Dicto.app/Contents/MacOS/dicto`. On Linux, `pkill -USR2 -x dicto` toggles recording too.

## Troubleshooting

Handy's [README](https://github.com/cjpais/Handy#troubleshooting) covers Linux display servers, paste methods, Vulkan and manual model installs. It applies to Dicto with two renames: the app folder is `io.github.dotims.dicto` instead of `com.pais.handy`, and the binary is `dicto` instead of `handy`. The `HANDY_*` environment variables keep their names.

To measure a slow transcription, replay its recording (saved under `recordings/` in the app folder) through the same model:

```bash
cd src-tauri
cargo run --release --example replay -- --model /path/to/model.gguf --language pl --perf recording.wav
```

## Development

Requirements: [Rust](https://rustup.rs/) and [Bun](https://bun.sh/); see [BUILD.md](BUILD.md) for system packages.

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-F32.gguf
bun run tauri dev      # run the app
bun run tauri build    # build installers into src-tauri/target/release/bundle
```

Checks: `bun run lint`, `bun run format:check`, `bun run check:translations` and `cd src-tauri && cargo test`. [AGENTS.md](AGENTS.md) describes the code layout and the fork's conventions.

## Releases

1. Raise the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`.
2. Run the **Release** workflow in GitHub Actions. It builds every platform into a draft release, with `latest.json` for the updater.
3. Publish the draft. Installed copies then offer the update.

Updates are signed with the key in the `TAURI_SIGNING_PRIVATE_KEY` repository secret; its public half is in `src-tauri/tauri.conf.json`.

## License

MIT, see [LICENSE](LICENSE). Dicto keeps Handy's copyright notice. The Handy name, logo, icon and brand assets belong to the Handy project and are not used here.

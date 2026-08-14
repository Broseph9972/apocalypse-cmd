# apocalypse-cmd

A terminal command for when the apocalypse hits and you still need to know
how to use your computer.

<!-- TODO: rewrite this intro. Short is good. -->
<!-- e.g. "Offline survival manual + troubleshooting toolkit for the terminal. No wifi. No cloud. No ChatGPT." -->

Everything lives on the disk in front of you. No wifi, no cloud, no ChatGPT.
The manual, the guides, the glossary, and (optionally) a small local AI are
all right here.

<!-- TODO: add your own tagline list here (also in apocalypse/data/taglines.json) -->

## Run it

```sh
cargo build --release
./target/release/apocalypse
```

<!-- TODO: fill in sizes / copy instructions once real -->

The result is a single ~1.3 MB binary. Copy it (plus a copy of your notes)
onto a USB stick while you still have the chance.

## Controls

| Key | Action |
| --- | --- |
| `←` / `→` | switch pages (Home, Manual, Guides, Terms, LLM, Setup) |
| `↑` / `↓` | move through lists |
| `Tab` | on the LLM page: focus the question box |
| `Enter` | choose / send / run |
| `Backspace` | Setup page: go back one step |
| `Space` | Setup page: tick an emergency module |
| `i` | Setup page: run the shown install command |
| `PgUp` / `PgDn` | scroll long text |
| `q` / `Esc` | quit |

## Pages

<!-- TODO: rewrite each one-liner so it says what you mean -->

- **HOME** – welcome, orientation, how to move around.
- **MANUAL** – explains how the machine works, from `man` to the boot
  process, in plain words.
- **GUIDES** – step-by-step repair procedures for common disasters.
- **TERMS** – plain-language glossary of the jargon.
- **LLM** *(optional)* – talk to a small local model through
  [Ollama](https://ollama.com) that is primed with a troubleshooting
  system prompt. Install a model, or let the app create a custom
  `apocalypse-troubleshooter` model with the prompt baked in.
- **SETUP** – one-time wizard. Asks about making a self-running package,
  installing Ollama, which AI model size (auto / small / medium), and which
  emergency modules to keep. Shows a disk-usage graph with projected space
  for each install. Writes `~/.config/apocalypse/config.json`.

## Self-running package

<!-- TODO: verify the exact filename and workflow, then rewrite -->

The Setup page can build `apocalypse-package` next to the binary: one
executable file (shell script + gzip'd binary) that unpacks itself into a
temp dir and runs. Needs only `gzip` on the target machine.

## Writing your own content

The content is stored as plain JSON in `apocalypse/data/`:

- `taglines.json` – the small subtext under the title. One is picked at
  random each launch.
- `manual.json` – list of `{ "title", "body" }` sections.
- `guides.json` – list of `{ "title", "summary", "steps", "verify",
  "commands" }` troubleshooting guides.
- `terminology.json` – list of `{ "term", "def" }` glossary entries.

<!-- TODO: replace the placeholder JSON files with real content -->

Edit a file, then `cargo build --release` again.

For runtime overrides that work without recompiling, drop files with the
same names into `~/.config/apocalypse/` (e.g. `~/.config/apocalypse/
taglines.json`). Files found there are used instead of the embedded ones.

## Config

Optional file `~/.config/apocalypse/config.json`:

```json
{
  "base_url": "http://localhost:11434",
  "model": "qwen2.5:0.5b",
  "custom_model": "apocalypse-troubleshooter",
  "system_prompt": "You are a patient, practical offline sysadmin...",
  "model_choice": "auto",
  "zip_package": true,
  "install_ollama": true,
  "emergency_modules": ["linux commands"]
}
```

<!-- TODO: explain each field once the setup page is final -->

The `system_prompt` is the custom prompt sent to the model, and is also
baked into the `custom_model` when you create it from the LLM page.

## Planned

<!-- TODO: prune / rewrite -->

- Wikipedia (whole encyclopedia, offline) via Kiwix.
- Self-unzipping: if the tool is stored compressed, detect it and ask to
  unpack itself in plain words, no commands required.

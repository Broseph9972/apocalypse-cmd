# apocalypse-cmd

A terminal command for when the apocalypse hits and you still need to know
how to use your computer.

Everything lives on the disk in front of you. No wifi, no cloud, no ChatGPT.
The manual, the guides, the glossary, and (optionally) a small local AI are
all right here.

## Run it

```sh
cargo build --release
./target/release/apocalypse
```

The result is a single ~1.3 MB binary. Copy it (plus a copy of your notes)
onto a USB stick while you still have the chance.

## Controls

| Key | Action |
| --- | --- |
| `←` / `→` | switch pages (Home, Manual, Guides, Terms, LLM) |
| `↑` / `↓` | move through lists |
| `Tab` | on the LLM page: focus the question box |
| `Enter` | LLM page: send your question / run a tool |
| `PgUp` / `PgDn` | scroll long text |
| `q` / `Esc` | quit |

## Pages

- **HOME** – welcome, orientation, how to move around.
- **MANUAL** – explains how the machine works, from `man` to the boot
  process, in plain words.
- **GUIDES** – step-by-step repair procedures for common disasters.
- **TERMS** – plain-language glossary of the jargon.
- **LLM** *(optional)* – talk to a small local model through
  [Ollama](https://ollama.com) that is primed with a troubleshooting
  system prompt. Install a model, or let the app create a custom
  `apocalypse-troubleshooter` model with the prompt baked in.

## Writing your own content

The content is stored as plain JSON in `apocalypse/data/`:

- `taglines.json` – the small subtext under the title. One is picked at
  random each launch.
- `manual.json` – list of `{ "title", "body" }` sections.
- `guides.json` – list of `{ "title", "summary", "steps", "verify",
  "commands" }` troubleshooting guides.
- `terminology.json` – list of `{ "term", "def" }` glossary entries.

Edit a file, then `cargo build --release` again.

For runtime overrides that work without recompiling, drop files with the
same names into `~/.config/apocalypse/` (e.g. `~/.config/apocalypse/
taglines.json`). Files found there are used instead of the embedded ones.

## Configuring the LLM

Optional file `~/.config/apocalypse/config.json`:

```json
{
  "base_url": "http://localhost:11434",
  "model": "qwen2.5:0.5b",
  "custom_model": "apocalypse-troubleshooter",
  "system_prompt": "You are a patient, practical offline sysadmin..."
}
```

The `system_prompt` is the custom prompt sent to the model, and is also
baked into the `custom_model` when you create it from the LLM page.

## Planned

- Self-unzipping: if the tool is stored compressed (to save space), it will
  detect that and ask to unzip itself in plain words, no commands required.

# source-config

A Cargo subcommand to manage Cargo source registry configuration.

## Install

```bash
cargo install source-config
```

## Usage

```bash
cargo source-config show              # list built-in sources
cargo source-config get               # show current source
cargo source-config set rsproxy       # switch to rsproxy
cargo source-config set official      # revert to official crates.io
```

## Commands

| Command | Description |
|---|---|
| `show` | List built-in sources (recorded in this tool) |
| `get` | Show current source from Cargo `config.toml` |
| `set <name>` | Switch to a source |

`cur` and `current` are accepted as aliases for `get`.

## Built-in sources

| Name | Registry |
|---|---|
| `official` | clears `replace-with`, uses official crates.io |
| `rsproxy` | `sparse+https://rsproxy.cn/index/` |
| `aliyun` | `sparse+https://mirrors.aliyun.com/crates.io-index/` |
| `ustc` | `sparse+https://mirrors.ustc.edu.cn/crates.io-index/` |
| `tuna` | `sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/` |
| `sjtu` | `sparse+https://mirrors.sjtug.sjtu.edu.cn/crates.io-index/` |

## Config location

Reads and writes `$CARGO_HOME/config.toml`, falling back to `~/.cargo/config.toml`.

- Windows: `%USERPROFILE%\.cargo\config.toml`
- Unix: `$HOME/.cargo/config.toml`

If `CARGO_HOME` is set, that path is used instead.

## How it works

`set <name>` writes:

```toml
[source.crates-io]
replace-with = "<name>"

[source.<name>]
registry = "<index>"
```

`set official` removes `replace-with` from `[source.crates-io]`, so Cargo falls back to the official crates.io.

Existing comments and formatting in `config.toml` are preserved.

## License

MIT OR Apache-2.0

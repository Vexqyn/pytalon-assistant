<div align="center">
  <img src="https://github.com/user-attachments/assets/33dbbdea-f22b-418d-9640-ee57a74e88d1" alt="Pytalon Transparent Logo" width="250" style="margin-bottom: -10px;"/>
</div>

<p align="center">
  <a href="https://github.com/Vexqyn/pytalon-assistant"><img src="https://img.shields.io/badge/Pytalon-2.3.01-brightgreen?style=for-the-badge" alt="Pytalon 2.3.01"></a>
  <img src="https://img.shields.io/badge/Rust-Pure%20Native%20Rust-orange?style=for-the-badge" alt="Pure Native Rust">
  <img src="https://img.shields.io/badge/Runtime-single%20binary-success?style=for-the-badge" alt="Single native binary">
  <img src="https://img.shields.io/badge/Interface-console-lightgrey?style=for-the-badge" alt="Console interface">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge" alt="MIT License"></a>
</p>

---

> ## ⚠️ IMPORTANT ANNOUNCEMENT — PLEASE READ
>
> **Pytalon is now being rewritten and ported from Python to the Pure Native Rust System Programming Language.**
>
> - This repository ships **Pytalon 2.3.01** — the **development build** of the native Rust port. It is an active work in progress and **not** a final stable release. Expect rough edges and moving parts.
> - The complete, finished Python implementation is still available if you want the stable experience.
> - **Download the Python release — Pytalon 2.3, Major Flagship — here:**
>
>   👉 [**github.com/Vexqyn/pytalon-assistant/releases/tag/v2.3-Major-Flagship**](https://github.com/Vexqyn/pytalon-assistant/releases/tag/v2.3-Major-Flagship)

---

# 🦀 Pytalon 2.3.01 — Pure Native Rust

> *"A rewrite is not a translation. It is the same promise, rebuilt on a foundation that can carry it further."*
> — **Pytalon 2.3.01 Creed**

**Pytalon 2.3.01 has landed — and it is written in Pure Native Rust.**

This is the release where the **entire application moves from Python to the Pure Native Rust System Programming Language**. Not a wrapper. Not a script that shells out to an interpreter. The assistant engine, the conversation rules, the memory store, the console, and the Python-teaching plugin are now real Rust, compiled into a single native binary.

The Python original stays in the project's history as the reference this port is verified against, so the Rust build behaves like the 2.3.01 you already know — while gaining a native foundation, a better console, and an embedded Python runtime for practice.

**This is a development build of that port.** It is real and runnable, but it is a work in progress — the codebase is being ported and verified topic by topic against the Python flagship.

### What this port delivers

| Pillar | What changed in 2.3.01 |
|--------|------------------------|
| 🦀 **Full Rust rewrite** | The whole app — engine, rules, memory, console, plugin — is now Pure Native Rust. One binary, no interpreter to install. |
| ⌨️ **Better console experience** | A real line editor (**RustyLine**) replaces the bare `input()` prompt: history, hints, and tab-completion. |
| 🐍 **Python inside the binary** | Practice code runs on **RustPython**, a pure-Rust Python interpreter compiled straight into Pytalon. No system Python needed. |
| 🧩 **Real plugin architecture** | A `Plugin` trait + host routes each topic to the plugin that declares it. Python teaching is now just the first plugin. |
| 🗄️ **Static brain as data** | Phrases, patterns, thresholds, behavior markers, and topic graphs live as Rust data modules under `src/static_database/`. |
| 💾 **Memory, ported natively** | Profile, progress, session journal, and welcome-back flow reimplemented in Rust — same privacy promise, now native. |

**Native binary. Zero system runtime. Same honest Non-AI intelligence.**

---

## 🚀 The Journey to 2.3.01

| Version | Milestone |
|---------|-----------|
| **v1.0.1 – v1.0.2** | Foundation: 10 topics, basic validation, beginner-friendly explanations |
| **v1.0.3 Preview** | Added Data Types & Conditional Statements; practice for ALL topics; slang database |
| **v1.0.4 Preview** | Added Lists; Conversational Intent Detection; Temporary Memory; Smart Validators; Modular Codebase; Enhanced Practice System |
| **v1.0.5 Preview** | 4 bug fixes: negation handling, intro formatting, menu mismatch, negation gaps |
| **v1.0.5 Pre-Release 1** | 4 critical fixes: infinite loops, `exit()` crash, Ctrl+C crash, "maybe later" false positive |
| **v1.0.5 Pre-Release 2** | 4 final fixes: clean `exit()` termination, EOFError handling, resource cleanup, expanded loop detection |
| **🎉 Pytalon 2.0** | Stable Release — all features polished, 18 bugs squashed |
| **🔧 Pytalon 2.1** | Hotfix Release — 20 bugs fixed, 4 new features, database upgrades |
| **✨ Pytalon 2.2** | Stable Release — Defer/Pause Intent System, State Management, massive database expansion, codebase refactoring |
| **🚀 Pytalon 2.3** | Major Flagship Release — architecture overhaul, body + memory packages, permanent persistent memory, behavior learner, database huge upgrade, deepest polish pass yet |
| **🦀 Pytalon 2.3.01** | **Pure Native Rust rewrite** — full Python → Rust port, RustyLine console, embedded RustPython, plugin architecture, native single binary |

---

## ✨ What's New in Pytalon 2.3.01

### 🦀 1. Pure Native Rust Rewrite (Major)

Pytalon is no longer a Python program. Every layer now lives in Rust:

| Layer | Native Rust module | Responsibility |
|-------|--------------------|----------------|
| **App** | `src/app/` | Session flow, opening conversation, topic selection, plugin dispatch |
| **Assistant body** | `src/assistant/` | Input validation, rule-based intent detection, behavior learner, text matching |
| **Memory** | `src/memory/` | Profile + progress JSON, session journal, in-session context |
| **Console** | `src/console.rs` | Prompts, colours, history, hints, completion (RustyLine) |
| **Knowledge DB** | `src/static_database/` | Every phrase, pattern, threshold, and topic graph — as Rust data |
| **Plugins** | `src/plugins/` | Plugin trait + host; Python teaching as the first plugin |
| **Practice runner** | `src/sandbox.rs` | Embedded Python execution + safety checks |

The old Python layers map one-to-one onto real Rust modules — **single responsibility survives the port**, now with a compiler enforcing it.

### ⌨️ 2. Better Console Experience — RustyLine (New)

The Python build asked questions with a plain `input()`. The Rust build asks them through **RustyLine**, a pure-Rust readline replacement:

| Console upgrade | What you get |
|-----------------|--------------|
| **Command history** | Scroll previous input with the arrow keys; persisted to a history file |
| **Line editing** | Cursor movement, home/end, and word jumps — just like a shell |
| **Inline hints** | A matching command previews as you type |
| **Tab-completion** | Complete prompts and options instead of retyping them |
| **Cross-platform** | The same behaviour on Windows, macOS, and Linux |
| **Piped-safe fallback** | Falls back to plain stdin when input is scripted, so automation still works |

### 🐍 3. In-App Python Execution — RustPython (New)

The teaching plugin lets you write and run Python inside Pytalon. In 2.3.01 that execution is powered by **RustPython**, a complete Python interpreter implemented in Rust:

| Execution upgrade | Detail |
|-------------------|--------|
| **Embedded runtime** | The interpreter is compiled into the Pytalon binary — no system Python install |
| **Native parse & run** | Submitted code is parsed and executed by the embedded interpreter |
| **Frozen standard library** | Stdlib support is baked into the build, so practice is self-contained |
| **Captured output** | Program output is captured and shown back to the learner |
| **Canned input** | Practice `input()` is answered by fixtures — the terminal is never stolen |
| **Line-step limit** | A step-limit guards against runaway loops |
| **Pinned release** | The interpreter and its integer backend are version-pinned for stable behavior |

### 🧩 4. Plugin Architecture (New)

Teaching is now a plugin, not the whole product:

| Piece | What it does |
|-------|--------------|
| **`Plugin` trait** | Declares `topics()`, `teach()`, and `practice()` for a field |
| **Plugin host** | Registers plugins and routes each topic to the one that declares it |
| **Python teaching plugin** | The first plugin — 13 fundamentals, from Hello World to Lists in Python |
| **Swap-friendly** | Replace the teaching plugin, or write an entirely new field |

The engine never mentions Python. Add a plugin, register it, and Pytalon teaches that field.

### 💾 5. Persistent Memory, Ported Natively

The permanent-memory promise from 2.3 carries over, now implemented in Rust:

| Memory piece | What it stores | Where |
|--------------|----------------|-------|
| **Learner profile** | Name, optional username, display name | `Pytalon_Memory/store/learner_profile.json` |
| **Long-term progress** | Completed topics, practice attempts, last topic, defer count, session stats | `Pytalon_Memory/store/long_term_memory.json` |
| **Session snapshots** | Dated copies for offline review | `Pytalon_Memory/store/session_snapshots/` |

**The privacy promise is unchanged:** Pytalon remembers **how you learn, not what you said**. Patterns and progress only — no full chat logs, no cloud, no network calls.

### 🗄️ 6. The Static Brain, Now as Rust Data

The `config.py` brain (~3,200+ lines of curated language) is ported into typed Rust data modules under `src/static_database/`:

| Bank | What lives there |
|------|------------------|
| **Response banks** | yes / no / exit × general, examples, and question phases |
| **Intent settings** | Confidence thresholds and priority ordering for the intent engine |
| **Validator word-sets** | teach-me, skip, exit-first-words, casual fillers, mixed yes/no |
| **Behavior rules** | Casual markers, emoji ranges, adaptive-learning thresholds |
| **Topic catalog & task specs** | Topic keywords, practice tasks, and canned inputs |

Change a phrase or threshold there and rebuild — no logic edits required.

### 🛡️ 7. Safety, Quality & Toolchain

| Area | Detail |
|------|--------|
| **Small dependency list** | `rustpython`, `rustyline`, `serde_json`, `chrono`, `regex`, `crc32fast`, `indexmap` |
| **Pinned interpreter** | RustPython AST crates and its big-integer backend are version-pinned |
| **MSRV recorded** | `rust-version = "1.100.1"` in `Cargo.toml` |
| **Release profile** | Tuned for size (`opt-level = 2`, `strip = true`) |
| **CI quality gate** | `cargo clippy --all-targets -- -D warnings`, `cargo build --locked`, `cargo test --locked` |

---

## ✅ Current Status: **NATIVE RUST DEVELOPMENT BUILD** 🦀

Pytalon 2.3.01 is the Pure Native Rust port in development, verified against the Python 2.3 flagship.

- **Written in Pure Native Rust** — engine, memory, console, and plugin all native
- **Single binary** — no external interpreter, no package manager step
- **Better console** — RustyLine history, hints, and tab-completion
- **Python inside the binary** — RustPython powers practice execution
- **Plugin architecture** — Python teaching is the first of many fields
- **Persistent memory** — name, progress, and sessions on your computer only
- **Honest Non-AI intelligence** — rules and thresholds; it **asks** when unsure
- **In active development** — still being ported and verified; expect rough edges

> Looking for the finished, stable experience? The complete **Python** flagship is still available:
> [Pytalon 2.3 — Major Flagship](https://github.com/Vexqyn/pytalon-assistant/releases/tag/v2.3-Major-Flagship).

---

## 🎯 What's Next?

- Finish verifying the Rust port topic by topic against the Python reference
- Expand the plugin surface so new fields are easy to add
- More topics and advanced modules on the roadmap (OOP, File I/O, Error Handling, Modules)
- Grow the native static-database coverage as learner speech evolves
- Keep the dependency list small and the console fast

**The future is native. The future is Rust.** 🦀

— M. Qasim Farooqi (@acubura)

---

## ⭐ Support the Project

If this assistant helped you learn Python, please consider giving it a star!

[![Star on GitHub](https://img.shields.io/github/stars/Vexqyn/pytalon-assistant?style=flat&logo=github&logoColor=white&label=Stars&color=blue)](https://github.com/Vexqyn/pytalon-assistant)

It helps more learners discover this project.

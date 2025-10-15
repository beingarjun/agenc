# Agen — Design & Quickstart

This repository contains the `agenc` transpiler (Agen → C) and a minimal example. Below is the design philosophy, syntax overview, toolchain notes, and usage instructions for the project.

---

## 1. DESIGN PHILOSOPHY

Agen is a compiled, agent-oriented, C-like language designed for:

- **Speed:** Runs as a native binary (via C or LLVM backend)
- **Simplicity:** Readable syntax for both humans and AI (LLMs)
- **Safety:** Deterministic execution and controlled memory
- **Scalability:** Built to support distributed, autonomous “agents”

Think of Agen as: “If Python and C had a baby trained by Rust — optimized for AI agents.”

## 2. BASIC SYNTAX OVERVIEW

Agen’s syntax is intentionally minimal and familiar.

Example: “Hello World”

```agen
fun main() {
  print("Hello, Agent!");
}
```

Syntax Rules

- Statements end with a semicolon (`;`)
- Blocks use curly braces `{ }`
- Whitespace and indentation are flexible (not syntax-dependent)

Comments:

```agen
// Single-line comment
/* Multi-line comment */
```

## 3. DATA TYPES

Agen starts with dynamic typing, with strict runtime rules.

- Number: `let x = 10;`  — 64-bit float or integer
- Bool: `let flag = true;`
- String: `let name = "Agen";` — UTF-8 string
- Array: `let a = [1, 2, 3];` — mutable ordered collection
- Map: `let m = {"x": 10, "y": 20};` — key-value dictionary
- Nil: `let x = nil;` — represents "no value"

v2+: optional static typing annotations planned (e.g. `let count: int = 10;`).

## 4. VARIABLES

- `let x = 5;` — immutable
- `let mut y = 10;` — mutable
- `y = y + 2;` — only if `mut`

`let` declares a variable; `mut` enables mutation (Rust-style safety).

## 5. OPERATORS

- Arithmetic: `+`, `-`, `*`, `/`, `%`
- Comparison: `==`, `!=`, `<`, `>`, `<=`, `>=`
- Logical: `and`, `or`, `!`
- Assignment: `=`, `+=`, `-=`, etc.

## 6. CONTROL STRUCTURES

If / Else

```agen
if (x > 0) {
  print("Positive");
} else {
  print("Non-positive");
}
```

While Loop

```agen
let mut i = 0;
while (i < 5) {
  print(i);
  i = i + 1;
}
```

For Loop

```agen
for (let i = 0; i < 10; i = i + 1) {
  print(i);
}
```

## 7. FUNCTIONS

Basic

```agen
fun add(a, b) {
  return a + b;
}
```

First-Class Functions (Closures — v2 planned)

```agen
fun make_adder(x) {
  return fun(y) { return x + y; };
}

let add5 = make_adder(5);
print(add5(3));  // 8
```

## 8. STANDARD LIBRARY (v1)

Minimal, by design.

- `print(x)` — Output to console
- `len(x)` — Length of string/array/map
- `clock()` — Get system time (seconds)
- `read_file(path)` — Read file contents
- `write_file(path, data)` — Write data to file

Later: JSON, network I/O, agents, and math libraries.

## 9. MEMORY MODEL

- Stack for local variables
- Heap for arrays, maps, and closures
- Garbage collection: reference counting (v1)
- Planned v2: mark-and-sweep GC + arena allocators for agents

## 10. ERROR HANDLING

- v1: Exception-style with runtime error messages
- v2: `try { ... } catch (e) { ... } finally { ... }` planned

Example

```agen
fun div(a, b) {
  if (b == 0) throw "Division by zero";
  return a / b;
}
```

## 11. MODULES (v2+)

Modules allow you to organize code into separate `.agen` files.

```agen
import "math";

fun main() {
  print(math.pi);
}
```

Official file format: `.agen`

All Agen source files MUST use the `.agen` extension. This repository, examples, tooling and CI treat `.agen` as the canonical file extension for Agen source code. Example files live in `examples/` and follow the extension (e.g. `examples/agent_pipeline.agen`).

Editor integration (recommended)

To get quick syntax highlighting and file recognition in editors like VS Code, add a simple file association to your workspace settings (or global user settings):

```json
// .vscode/settings.json
{
  "files.associations": {
    "*.agen": "plaintext"
  }
}
```

Later we will publish a proper VS Code language extension for `.agen` with syntax highlighting and snippets. For now associating `.agen` with `plaintext` or `c` will make your editor treat files correctly and enable extensions like bracket matching and basic editing features.

## 12. CONCURRENCY & AGENTS (v3+)

Agen’s unique goal is agentic concurrency — where functions behave like autonomous actors.

Planned Syntax

```agen
agent Worker {
  fun run(task) {
    print("Processing " + task);
  }
}

let a = spawn Worker();
a.send("Task A");
```

- `agent` defines a concurrent entity
- `spawn` creates a thread-safe instance
- `send` / `receive` for message-passing

## 13. COMPILATION FLOW (INTERNAL)

- Lexing: text → tokens
- Parsing: AST
- Codegen: AST → C
- Native Compilation: `cl.exe` or `gcc` builds binary
- Execution: native binary, deterministic
- Optional backend: LLVM or WebAssembly

## 14. TOOLCHAIN STRUCTURE

```
agen-c-transpiler/
 ├─ src/
 │   ├─ lexer.rs
 │   ├─ parser.rs
 │   ├─ ast.rs
 │   ├─ codegen_c.rs
 │   └─ main.rs
 ├─ examples/
 │   └─ fib.agen
 └─ target/
```

## 15. ADVANCED TOPICS

- Intermediate Representation (MIR)
- Static Type Inference (v3+)
- Escape Analysis & Copy-on-Write
- JIT compilation (long-term)

## 16. FUTURE VERSIONS

- v0.1 — C transpiler, basic stdlib
- v0.2 — File I/O, time, math
- v0.3 — LLVM backend
- v1.0 — Agent concurrency runtime
- v2.0 — REPL, package manager
- v3.0 — Gradual typing, LSP support

## 17. REAL-WORLD USE CASES

- Robotics / IoT
- AI Agents
- Autonomous Systems
- Finance
- Edge Computing

## 18. SAMPLE FULL PROGRAM

```agen
fun fib(n) {
  if (n < 2) return n;
  return fib(n - 1) + fib(n - 2);
}

fun main() {
  let mut i = 0;
  while (i < 10) {
    print(fib(i));
    i = i + 1;
  }
}
```

Compile (example):

```powershell
# Transpile to C
cargo run -- transpile examples/fib.agen -o examples/fib.c

# Compile produced C (Windows example using gcc/mingw)
gcc examples/fib.c -O2 -std=c11 -o examples/fib.exe
.
\examples\fib.exe
```

## 19. VISION: “AGENTIC NATIVE COMPUTING”

Long-term, Agen aims to be the native substrate for AI agents — where LLMs can:
- Generate code
- Compile locally
- Execute securely
- Communicate autonomously

---

## Quick notes & next steps

- I added this README to document the language design and how to run the transpiler.
- If you want, I can:
  - Run the transpiler and show the generated C for `examples/fib.agen`.
  - Add a `CONTRIBUTING.md`, `LICENSE`, and example CI steps.
  - Improve Windows tool detection in `src/main.rs` (e.g., prefer `gcc` on Windows or try `cl.exe` fallback).

Tell me which of the above you'd like next and I'll proceed.

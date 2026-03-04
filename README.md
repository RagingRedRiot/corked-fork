# Corked Fork CPL

<img src="cork.png" height=150/>

## Overview

A surface-level research proof-of-concept exploring how Windows Control Panel Applets (CPLs) can be abused as an execution vector. The goal was to understand what this attack primitive looks like in practice — not to build a fully-featured tool.

CPL files are DLLs loaded by Windows' `control.exe`. Because they are treated as trusted system components, they can be used to execute arbitrary code and establish network connections with minimal friction.

## What it does

When loaded, this CPL:

1. Makes an outbound HTTP request to retrieve the host's public IP address
2. Displays the result in a message box that auto-dismisses after one second

That's intentionally it. The point was to validate the concept end-to-end: load a CPL, run code, reach the network, surface a result.

## Why

CPL abuse is a documented but underexplored execution technique. This PoC served as a hands-on way to answer: *what does it actually take to stand this up?* The answer turned out to be relatively little, which is the interesting finding.

## Implementation notes

- Written in Rust, compiled as a `cdylib` (DLL)
- Exports the standard `CPlApplet` entry point consumed by `control.exe`
- Uses `reqwest` (blocking) for the HTTP call and the `windows` crate for API access
- A `MessageBoxTimeoutW` call surfaces the result without requiring user interaction to dismiss

## Scope

This is a research artifact. It demonstrates the primitive, not a complete attack chain. No persistence, no payload delivery, no evasion — just the execution vector itself.

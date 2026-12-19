# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-18

### Documentation
- **ci:** documentar contrato do espelho de checks no GitHub (ref #4 - ph3)

### Testing
- **ci:** teste de contrato do espelho de checks no GitHub (red) (ref #4 - ph4)

### Maintenance
- **ci:** espelho de checks no GitHub e imagem gost-ci via GHCR no canonico (ref #4 - ph5)

## [Unreleased]

### Changed
- Dioxus rebaixado de `0.8.0-alpha.1` para a linha estável `0.7` (resolvido em `0.7.10`) em todo o workspace — `muiraquita-ui`, `muiraquita-desktop`, `muiraquita-web` e `muiraquita-mobile`, incluindo `dioxus-ssr` (ref #6).

### Fixed
- Configuração de `[profile.release]` com LTO e strip, e linking estático `+crt-static` para musl libc (closes #2).

### Added
- Adequação aos padrões de engenharia da norma GOST.

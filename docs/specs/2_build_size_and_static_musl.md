# Especificação Técnica: Otimização de Binário e Linking Estático musl

- **Ticket**: #2
- **Escopo**: Configuração do perfil `[profile.release]` e flags de linking estático com musl libc no workspace Rust `muiraquita`.

## 1. Contexto e Motivação
A ausência de configurações explícitas em `[profile.release]` resulta em binários Dioxus/Rust com dezenas de megabytes (contendo símbolos DWARF desnecessários em produção, sem LTO agressivo e com codegen-units paralelas). Além disso, a compilação contra o target `*-unknown-linux-musl` sem `-C target-feature=+crt-static` pode gerar dependência do interpretador dinâmico musl.

## 2. Requisitos Técnicos
1. `Cargo.toml`:
   - `opt-level = "z"` ou `3` (otimização agressiva de tamanho/velocidade).
   - `lto = "fat"`.
   - `codegen-units = 1`.
   - `panic = "abort"`.
   - `strip = true`.
2. `.cargo/config.toml`:
   - Configurar `rustflags = ["-C", "target-feature=+crt-static"]` para os targets `x86_64-unknown-linux-musl` e `aarch64-unknown-linux-musl`.

## 3. Nota de Revisão — 2026-12-18 (ticket #7)

A auditoria de 2026-12-18 e o [ADR-001](../dev/adr-001-framework-de-ui-dioxus.md) separaram o que esta spec mistura:

- O **perfil de release otimizado** da seção 2 (LTO fat, `codegen-units = 1`, `panic = "abort"`, `strip`) segue válido para todo o workspace.
- A **meta de linking estático musl** (`+crt-static`) é incompatível com o cliente desktop, que é um WebView (Dioxus desktop) ligado dinamicamente às bibliotecas de sistema GTK/WebKitGTK. O desenho pós-Dioxus 0.7 sustenta a meta, no máximo, para membros sem WebView.

O destino da meta — restringi-la aos membros sem WebView ou abandoná-la — é a **questão aberta Q2 do ADR-001** e depende de decisão expressa da Lumen. Até lá, esta spec não deve ser lida como promessa de binário estático do cliente desktop, e o teste `tests/test_build_size_and_static_musl.sh` continua cobrindo apenas o perfil de release e a configuração musl declarada, não a entrega de um desktop estático.

## 4. Nota de Revisão — 2026-12-19 (ticket #10)

A **Q2 do ADR-001 foi decidida** pela Lumen em 2026-12-19, e o escopo desta spec passa a ser o seguinte:

- O **perfil de release otimizado** da seção 2 (LTO fat, `codegen-units = 1`, `panic = "abort"`, `strip`, `opt-level`) vale pro **workspace inteiro**, cliente desktop incluído.
- O **linking estático musl** (`+crt-static`, seção 2, item 2) vale **só pros membros sem WebView**: `muiraquita-domain`, `muiraquita-adapters` e futuros binários de servidor/CLI. O cliente desktop está **fora da meta por desenho** — WebView é biblioteca de sistema dinâmica, e nenhum documento deve prometer binário estático dele.
- O teste `tests/test_build_size_and_static_musl.sh` segue cobrindo o perfil de release e a configuração musl declarada, agora lidos com esse escopo: a configuração vale pros membros a que a meta se aplica, não como promessa de desktop estático.

Registro completo da decisão no adendo de 2026-12-19 do [ADR-001](../dev/adr-001-framework-de-ui-dioxus.md).

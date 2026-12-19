# ADR-001: Framework de UI — Dioxus 0.7 e o custo do cliente desktop

- **Status:** Aceito
- **Data:** 2026-12-18
- **Decisora:** Lumen
- **Tickets:** #6 (downgrade), #7 (esta revisão documental)
- **Substitui:** nenhuma decisão registrada — porque nenhuma existia

## Contexto

Até 2026-12-18, o Muiraquitã declarava **Dioxus 0.8.0-alpha.1** em todos os manifestos. `README.md` e `SPEC.md` tratavam “Dioxus 0.8” como premissa dada: não havia ADR, comentário de ticket, corpo de commit ou documento justificando a escolha de um pré-lançamento alpha, nem registrando o custo que ele impõe.

A auditoria de 2026-12-18 (conversa de CI externa, registrada nos tickets #4 e #6) provou por leitura de código, manifestos e `Cargo.lock`:

1. O workspace tem seis membros: `muiraquita-domain` (núcleo puro, sem framework), `muiraquita-adapters`, `muiraquita-ui` e três clientes — `muiraquita-desktop`, `muiraquita-web` e `muiraquita-mobile`.
2. O cliente desktop inteiro é um `main.rs` de três linhas, `dioxus::launch(muiraquita_ui::App)`, idêntico em espírito aos lançadores web e mobile. Ele **não chama nenhuma API nativa**: não há bandeja, menu, atalho global, diálogo de arquivo, janela customizada ou código GTK no repositório.
3. No Linux, a feature `desktop` do Dioxus é um WebView (`wry` sobre `tao`). No alpha, o `dioxus-desktop` dependia **incondicionalmente** de `tao`, `wry`, `muda`, `tray-icon`, `global-hotkey` e `rfd`, arrastando `gtk`, `gdk`, `glib`, `webkit2gtk`, `soup`, `javascriptcore`, `libappindicator` e `libdbus` como bibliotecas de sistema dinâmicas, resolvidas via `pkg-config`.
4. É essa pilha — e não código do Muiraquitã — que bloqueia a CI do PR #5: o job roda `cargo clippy/test --workspace` e morre compilando os `-sys` do desktop numa imagem sem a pilha GUI.
5. A spec do ticket #2 (`docs/specs/2_build_size_and_static_musl.md`) mira binário estático musl com `+crt-static`, objetivo incompatível na prática com um cliente WebView ligado dinamicamente a bibliotecas de sistema.

## Decisão

1. **O framework de UI do Muiraquitã é o Dioxus, na linha estável 0.7** (resolvida em 0.7.10 no ticket #6), em todos os membros do workspace. Pré-lançamentos (`-alpha`, `-beta`, `-rc`) não são premissa aceitável para o framework sem um novo ADR que o justifique.
2. **O cliente desktop continua existindo como cliente WebView** sobre a mesma `muiraquita-ui` dos clientes web e mobile. Nenhuma funcionalidade nativa é prometida por ele enquanto o código não a usar.
3. **O custo transitivo do desktop é um fato aceito e nomeado deste desenho** (seção seguinte), não um acidente a redescobrir a cada falha de CI.

## Custo transitivo explícito (Linux, Dioxus 0.7.10)

Comparação medida com `cargo tree` no ticket #6:

| Peça | 0.8.0-alpha.1 | 0.7.10 | Situação |
|---|---|---|---|
| `tao` | 0.35.3 | 0.34.8 | segue — janela/event loop do WebView |
| `wry` | 0.55.1 | 0.53.5 | segue — WebView |
| `webkit2gtk` / `-sys` | 2.0.2 | 2.0.1 | segue — motor do WebView, via `wry` |
| `gtk` / `gdk` / `glib` (0.18.x) | presentes | presentes | seguem — via `tao`, `wry` e `libappindicator` |
| `soup3`, `javascriptcore-rs` | presentes | presentes | seguem — via `webkit2gtk` |
| `muda` | 0.19.3 | 0.17.2 | segue — menus; **não usado pelo app** |
| `tray-icon` → `libappindicator` | 0.24.2 | 0.21.3 | segue — bandeja; **não usada pelo app** |
| `global-hotkey` | 0.7.0 | 0.7.0 | segue — atalhos; **não usado pelo app** |
| `rfd` | 0.17.2 | 0.17.2 | segue — diálogos; **não usado pelo app** |
| `libdbus-sys` / `dbus` | 0.2.7 / 0.9.12 | — | **saiu do lock** (o `tao` 0.34 não o puxa neste grafo) |

Consequências permanentes enquanto o desktop for WebView:

- Compilar `muiraquita-desktop` (e `muiraquita-mobile` em host desktop) exige as bibliotecas de desenvolvimento de GTK/WebKitGTK instaladas; a CI precisa de uma imagem com a pilha GUI (hoje: `gost-ci-gui`), não da imagem Rust enxuta.
- O binário desktop é **dinâmico** contra bibliotecas de sistema. Ele não é, e não pode ser tratado como, um binário estático portátil.
- Atualizações do Dioxus exigem repetir a comparação de árvore deste ADR antes de serem aceitas.

## Alternativas consideradas

1. **Manter o 0.8.0-alpha.1** — **recusada.** Pré-lançamento sem registro de decisão, com a mesma pilha do 0.7 e versões em movimento. Nada no código usa recurso exclusivo do alpha.
2. **Aposentar o binário desktop** e entregar só web/PWA e mobile (o cliente web já lança a mesma `App`) — **adiada, não recusada.** Elimina toda a pilha GTK/WebKitGTK da CI e do produto, mas é decisão de produto: ver questão aberta Q1.
3. **Trocar o renderer desktop** (egui, iced ou similar, sem WebView) — **recusada por ora.** Manteria um binário nativo sem GTK, mas a UI é RSX/Dioxus: trocar o renderer reescreve `muiraquita-ui` inteira. Custo desproporcional enquanto Q1 está aberta.
4. **Excluir o desktop do build padrão da CI** (`default-members`/seleção de pacotes), mantendo o crate no repositório — **adiada.** Barata e reversível, mas deixa o crate sem cobertura, apodrecendo em silêncio: é dívida assumida, não solução. Ver Q1.
5. **Pagar a `gost-ci-gui` completa** e apontar o job canônico do Muiraquitã para ela — **adiada.** Destrava a CI sem tocar no produto, ao custo permanente de sustentar a pilha GUI por um lançador de três linhas. Ver Q1.

## A contradição com a meta musl (spec do ticket #2)

A spec `docs/specs/2_build_size_and_static_musl.md` combina duas coisas diferentes:

- o **perfil de release otimizado** (`opt-level = "z"`, LTO fat, `codegen-units = 1`, `panic = "abort"`, `strip`) — válido para o workspace inteiro e mantido;
- a **meta de linking estático musl** (`+crt-static`) — que o desenho pós-0.7 **não sustenta para o cliente desktop**, porque WebView é biblioteca de sistema dinâmica.

Este ADR registra a incompatibilidade e o fato de que a meta, como está escrita, só poderia valer para membros sem WebView. **Este ADR não decide o destino da meta** — ver questão aberta Q2. Até lá, nenhum documento deste repositório deve prometer “binário estático” do Muiraquitã desktop.

## Questões abertas (dependem de decisão expressa da Lumen)

- **Q1 — Destino do cliente desktop.** Aposentar o binário (alternativa 2), mantê-lo pagando a imagem GUI na CI (alternativa 5) ou excluí-lo do build padrão da CI (alternativa 4)? Enquanto Q1 não é decidida, o PR #5 segue bloqueado pelo motivo registrado no ticket #4, e este bloqueio é **estado conhecido e aceito**, não defeito novo.
- **Q2 — Destino da meta musl da spec #2.** A meta de binário estático fica restrita aos membros sem WebView ou é abandonada? A spec #2 permanece como está, com a nota de revisão de 2026-12-18, até essa decisão.
- **Q3 — Cliente mobile.** O `muiraquita-mobile` usa o mesmo Dioxus e, compilado em host desktop, cai na mesma pilha. O desenho dele (alvos Android/iOS reais × runner desktop) precisa da mesma explicitação quando for exercitado.

## Consequências desta decisão

- README e SPEC passam a declarar Dioxus 0.7 e a apontar para este ADR; a premissa sem registro deixa de existir.
- O ticket #6 (downgrade) e este ADR são a base factual para decidir Q1: o downgrade **não** destrava o PR #5, porque a pilha WebView segue inteira no 0.7 — só o `dbus` saiu.
- Qualquer proposta futura de subir o Dioxus para um pré-lançamento, trocar de renderer ou aposentar um cliente começa por atualizar este ADR.

## Adendo — 2026-12-19: Q1 decidida e executada

Em 2026-12-18, às 23:26, a Lumen decidiu a **Q1**: vale a **alternativa 5** — o cliente desktop continua existindo como WebView, a fábrica **paga a `gost-ci-gui` completa** e o job de checks do Muiraquitã roda nela. As alternativas 2 (aposentar o desktop) e 4 (excluir o desktop do build padrão da CI) ficam como registro histórico de caminhos não tomados; este adendo não reescreve as seções originais deste ADR, que retratam o estado do conhecimento na data da decisão do framework.

Execução da decisão, com as provas:

- **gost-ci#70** (PR gost-ci#71, merge `4bded87` pela forja): a `gost-ci-gui` ganhou `libayatana-appindicator3-dev` (pro `libappindicator-sys`, presente nas duas árvores) e `libdbus-1-dev` (só pra árvore alpha transitória, ver abaixo). Republicação provada: run 3745 da forja `success` e digest de `ghcr.io/lumenpink/gost-ci-gui:latest` trocado pra `sha256:c17c1316…`, com pull anônimo conferido.
- **PR #5** (ticket #4, CI externa): o job de checks — canônico e espelho do GitHub — trocou `gost-ci-rust` por `gost-ci-gui` (commit `df30ae6`, com o teste de contrato e o documento permanente atualizados juntos). Run 3746 `success` no head exato, merge pela forja (`2d0c00f6`), espelho em paridade (main idêntica na Gambi e no GitHub) e GitHub Actions verde pelo push do espelho (run 50439722695, `completed/success`).
- **PR #8** (ticket #6, downgrade): atualizado sobre a main nova (merge `2fddf41`), run 3756 `success` no head exato e merge pela forja (`eb891369`). A main passa a ser, ao mesmo tempo, Dioxus 0.7.10 e checks na imagem gui — o bloqueio do ticket #4 está encerrado nas duas frentes.
- **Este PR #9** pousa este ADR na main já com o presente adendo.

Consequências e pendências que sobrevivem à Q1:

- Com a main no Dioxus 0.7, o `libdbus-1-dev` da `gost-ci-gui` ficou **sem consumidor vivo** (o `tao 0.34.8` não puxa `libdbus-sys`): ele só existia pra árvore alpha compilar durante a transição. A remoção dele da imagem é a limpeza futura registrada no gost-ci#70.
- **Q2** (destino da meta musl da spec #2) e **Q3** (cliente mobile) seguem abertas, sem alteração.
- O custo permanente assumido é o da seção “Custo transitivo explícito”: sustentar a imagem GUI com a pilha GTK/WebKitGTK enquanto houver cliente desktop WebView.

## Adendo — 2026-12-19: Q2 e Q3 decididas

Em 2026-12-19, a Lumen decidiu as duas questões que restavam abertas neste ADR (registro no ticket #10). Este adendo não reescreve as seções originais, que retratam o estado do conhecimento em 2026-12-18, nem o adendo da Q1.

**Q2 — destino da meta musl da spec #2: decidida.** A meta de binário estático musl vale **só pros membros sem WebView** — `muiraquita-domain`, `muiraquita-adapters` e futuros binários de servidor/CLI. O cliente desktop, que é um WebView ligado dinamicamente às bibliotecas de sistema GTK/WebKitGTK, está **fora da meta por desenho**: não é dívida a pagar nem promessa adiada, é exclusão deliberada de escopo. O perfil de release otimizado (`opt-level = "z"`, LTO fat, `codegen-units = 1`, `panic = "abort"`, `strip`) segue válido pro workspace inteiro, desktop incluído. A spec do ticket #2 foi atualizada pra esse escopo no ticket #10.

**Q3 — destino do cliente mobile: decidida.** O `muiraquita-mobile` é **cliente de verdade** no plano do Muiraquitã: fica, **com o mesmo cuidado do web**. Não é casca experimental nem membro secundário. A explicitação de desenho que a redação original da Q3 pedia (alvos Android/iOS reais × compilação em host desktop, que cai na mesma pilha GUI) passa a ser trabalho de engenharia desse cliente quando ele for exercitado — não é mais uma questão de existência.

Com este adendo, **não restam questões abertas neste ADR**. Decisões futuras sobre framework, renderer ou clientes começam por um novo adendo ou por um ADR que substitua este.

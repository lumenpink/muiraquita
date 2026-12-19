# Contrato de engenharia: Dioxus 0.7 no Muiraquitã

- **Ticket:** #6
- **Decisão de origem:** Lumen, 2026-12-18
- **Natureza:** contrato permanente de engenharia para o downgrade do framework de UI. A decisão arquitetural e suas alternativas pertencem ao [ADR-001](adr-001-framework-de-ui-dioxus.md), criado pelo ticket #7; este documento registra o comportamento exigido da mudança de dependência.

## Estado anterior

O workspace declarava `dioxus` e `dioxus-ssr` em `0.8.0-alpha.1` nos crates `muiraquita-ui`, `muiraquita-desktop`, `muiraquita-web` e `muiraquita-mobile`.

A auditoria de 2026-12-18 reconstruiu pelo `Cargo.lock` que a feature `desktop` desse alpha arrasta, no Linux, `dioxus-desktop`, `tao`, `wry`, `muda`, `tray-icon`, `global-hotkey` e `rfd`, além da pilha de sistema GTK/WebKitGTK. Nenhuma API nativa correspondente é usada pelo código do Muiraquitã: o cliente desktop apenas lança a mesma `App` dos clientes web e mobile.

## Comportamento exigido

1. Todos os manifestos do workspace devem declarar a linha estável `0.7` para `dioxus` e `dioxus-ssr`; nenhum manifesto pode continuar em `0.8.0-alpha.1`.
2. O `Cargo.lock` deve ser regenerado pelo Cargo, nunca editado à mão.
3. As quebras de API entre o alpha e a linha estável devem ser corrigidas com a menor mudança capaz de preservar o comportamento visível da UI.
4. Formatação, clippy com warnings negados e testes devem passar nos membros que não dependem de bibliotecas de sistema ausentes do ambiente local.
5. Se o membro desktop continuar exigindo bibliotecas de sistema GTK/WebKitGTK ausentes, esse fato deve ser provado e registrado; não se deve disfarçar a ausência com uma troca de imagem neste ticket.
6. O fechamento deve comparar a árvore do desktop no alpha e no 0.7, nomeando o destino de `tao`, `wry`, `muda`, `tray-icon`, `global-hotkey`, `rfd`, `libappindicator` e `libdbus`, e deve declarar o efeito dessa comparação sobre o bloqueio do PR #5.

## Validação registrada (2026-12-18)

- Contrato `tests/test_dioxus_0_7.sh`: 5/5 verificações verdes, incluindo a seção de mutação.
- `cargo fmt --all -- --check`: limpo.
- Clippy com `-D warnings` e testes: verdes em `muiraquita-domain`, `muiraquita-adapters` e `muiraquita-ui` (20 testes).
- `cargo check -p muiraquita-web`: verde.
- `muiraquita-desktop` e `muiraquita-mobile` (no host) não compilam nesta VM por ausência da biblioteca de sistema `gdk-3.0` (`gdk-sys`), exigida pela pilha `tao`/`wry` que a feature desktop do Dioxus 0.7 **mantém**. O `cccp hygiene` de workspace falha somente nesse ponto ambiental. O desktop permanece pendente de imagem de CI com a pilha GUI — o downgrade, sozinho, não o destrava (ver laudo do ticket #6 e atualização do ticket #4).

## Não objetivos

- Aposentar o cliente desktop.
- Trocar o renderer ou reescrever componentes.
- Resolver a política de imagens de CI.
- Declarar uma nova meta para binário musl. A contradição entre WebView desktop e linking estático musl é matéria do ADR do ticket #7 e só pode ser fechada sem ressalvas por decisão expressa da Lumen.

# Spec: Adoção do Tekó como modelo interno único e ponte JF2 (#12)

## Contexto

Decisões do grill de desenho de 2026-12-19 (registro
`REGISTRO-DECISOES-TEKO-MUIRAQUITA-2026-12-19.md`, conversa
Trama/Muiraquitã). O modelo de mensagem universal
(UniversalEntry + UniversalReaction) virou o crate dedicado **Tekó**
(`lumen/teko`, Apache-2.0), publicado no registro da Gambi como
`teko 0.1.0-dev.1`. O Trama já consome (trama#71). Esta fatia é a
adoção no Muiraquitã.

Hoje o `muiraquita-domain` tem um tipo próprio de entrada, o
`Jf2Entry`, que é ao mesmo tempo formato de fio do Microsub e modelo
interno de leitura, e um tipo paralelo de composição, o
`MicropubDraft`. É o desenho que a decisão D1 recusou: dois modelos
vivos, com o campo de protocolo `_indieinabox` dentro do modelo de
leitura.

## Decisões que regem a fatia

- **D1 — modelo interno único:** o UniversalEntry do Tekó é o modelo
  interno único do Muiraquitã, na leitura e na composição. JF2 é
  formato de fio, conhecido só pelo adapter Microsub.
- **D5 — ponte na borda:** a tradução JF2↔UniversalEntry mora no
  consumidor, em `crates/muiraquita-domain` (módulo `bridge`). O Tekó
  não conhece JF2. (JF2 é o formato; Microsub é o protocolo.)
- **Cláusula pétrea 2 — sem campos ignoráveis:** o que é do protocolo
  IndieInABox (rede de origem, servidor de origem, capabilities,
  enquete, reels) vira `extensions` da entrada, sob a chave
  `indieinabox`; a rede de origem é exibida como badge derivado na
  borda, nunca como campo do modelo.
- **D5 — autor e CW de primeira classe:** autor vem do `Author` do
  Tekó e o aviso de conteúdo do campo `content_warning` do modelo —
  o CW sai de dentro da extensão `_indieinabox`, onde morava.
- **D2 — syndication dividido:** `mp-syndicate-to` é intenção do ato
  de compor: vai como parâmetro separado da chamada de publicação,
  nunca como campo da entrada.

## O desenho

### Dependência

`muiraquita-domain` ganha `teko = { version = "=0.1.0-dev.1",
registry = "gambi" }` (pin exato) e re-exporta os tipos do modelo. O
registro entra no `.cargo/config.toml` do repo
(`sparse+https://gambi.2lp.in/api/packages/lumen/cargo/`, pacotes
públicos, leitura anônima), para a CI das duas forjas resolver.

### A ponte (`muiraquita-domain/src/bridge.rs`)

- `entry_from_jf2(Jf2Entry) -> UniversalEntry` e
  `entry_to_jf2(&UniversalEntry) -> Jf2Entry`: a tradução nos dois
  sentidos. Mapeamento: `uid`/`url` → `id`/`canonical_url`; slug
  derivado da cauda do caminho da URL; tipo derivado das propriedades
  (`like-of` → Like, `repost-of` → Repost, `in-reply-to` → Reply,
  `name` → Article, `photo` → Photo, senão Note); `name` → `title`;
  `summary` → `summary`; conteúdo textual → `body_markdown` (o HTML
  do fio não entra no modelo); `author` (h-card) → `Author`;
  `category` → `tags`; `photo` → anexos de imagem (mime pela
  extensão, heurística de borda documentada); interações para
  `interaction`; `_indieinabox.content_warning` →
  `content_warning`; o restante do `_indieinabox` → `extensions`.
- `iiab_extension(&UniversalEntry) -> IiabExtension` e
  `set_iiab_extension(&mut UniversalEntry, IiabExtension)`: a vista
  tipada da extensão — badge, capabilities, enquete e reels são
  lidos dela, na borda.
- `display_title(&UniversalEntry)` e `author_name(&UniversalEntry)`:
  as mesmas regras de apresentação que o `Jf2Entry` tinha, agora
  sobre o modelo.
- Construtores de composição `compose_note`, `compose_article` e
  `compose_reply`, que devolvem o `UniversalEntry` a publicar (sem
  id/URL/data — quem atribui é o servidor), com as hashtags do corpo
  promovidas a `tags` como o rascunho antigo fazia.
- `micropub_payload(&UniversalEntry, syndicate_to: &[String])`:
  a serialização Micropub (JSON `h-entry`) a partir do modelo, no
  mesmo formato que o `MicropubDraft::to_json_payload` produzia —
  incluindo `_indieinabox_cw` a partir do `content_warning` do
  modelo e `_indieinabox_poll` a partir da extensão.

### Portas e adapters

- `MicrosubPort::get_timeline` passa a devolver `TimelinePage`
  (`items: Vec<UniversalEntry>`). O `TimelineResponse` continua
  existindo como tipo de fio: o adapter HTTP o desserializa e
  traduz pela ponte antes de devolver a página.
- `MicropubPort::create_post` passa a receber
  `(&UniversalEntry, syndicate_to: &[String])`.
- O fake em memória guarda `Vec<UniversalEntry>`: as sementes
  nascem como JF2 (a forma realista do fio) e entram pela ponte;
  a votação em enquete muta a extensão tipada da entrada.
- `MicropubDraft` e `PostKind` são removidos: o composer compõe
  `UniversalEntry` direto (abas por `EntryType`), e o
  `handle_publish` publica o modelo.

### UI

`AppState.entries` vira `Signal<Vec<UniversalEntry>>` e o
`EntryCard` recebe `UniversalEntry`, lendo autor/CW do modelo e
badge/enquete/capabilities da vista da extensão. Nada muda no
desenho visual — só a fonte dos dados (fora de escopo mexer em UI
além do necessário para ligar o novo modelo).

### Reações

O `UniversalReaction` é re-exportado pelo domain como o tipo de
reação do modelo. Nenhum fluxo interno atual materializa reações
(as interações de saída são pedidos do protocolo Microsub,
`MicrosubRequest::Interact`, que seguem como DTO de fio) — nenhum
uso é inventado nesta fatia.

## Critérios de aceite

- `muiraquita-domain` sem tipo próprio de entrada concorrente com o
  UniversalEntry (`Jf2Entry` resta só como formato de fio do
  adapter Microsub, no módulo `jf2`).
- Leitura (timeline) e composição operando sobre
  UniversalEntry/UniversalReaction, com JF2 apenas no adapter
  Microsub.
- `_indieinabox.network` ausente do modelo interno; origem de rede
  exibida como badge derivado na borda.
- Suíte verde, CI verde no head exato do PR (checks do GitHub),
  merge pela forja.

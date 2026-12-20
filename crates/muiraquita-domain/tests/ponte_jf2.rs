//! Testes da ponte JF2↔UniversalEntry e da adoção do Tekó (#12, spec 03).
//!
//! O modelo interno é o `UniversalEntry` do Tekó; JF2 é formato de fio
//! do adapter Microsub. A ponte mora no `muiraquita-domain` (D5).

use muiraquita_domain::bridge::{
    author_name, compose_article, compose_note, compose_reply, display_title, entry_from_jf2,
    entry_to_jf2, iiab_extension, micropub_payload, set_iiab_extension,
};
use muiraquita_domain::iiab::{Capability, IiabExtension, NetworkOrigin, Poll, PollOption};
use muiraquita_domain::jf2::{AuthorCard, EntryContent, Jf2Entry};
use muiraquita_domain::{Author, EntryType, MediaAttachment, MediaKind, UniversalEntry};

fn jf2_base() -> Jf2Entry {
    Jf2Entry {
        entry_type: "entry".to_string(),
        uid: None,
        url: None,
        published: None,
        name: None,
        summary: None,
        author: None,
        content: None,
        category: vec![],
        in_reply_to: vec![],
        like_of: vec![],
        repost_of: vec![],
        photo: vec![],
        indieinabox: None,
    }
}

/// Post do Fediverse com CW e rede de origem no `_indieinabox` — a
/// forma realista que um servidor Microsub entrega.
fn amostra_fediverse() -> Jf2Entry {
    Jf2Entry {
        uid: Some("https://mastodon.social/@amigo/987654321".to_string()),
        url: Some("https://mastodon.social/@amigo/987654321".to_string()),
        published: Some("2026-10-06T16:30:00Z".to_string()),
        name: None,
        summary: Some("Alerta de Spoiler sobre o novo framework".to_string()),
        author: Some(AuthorCard {
            card_type: "card".to_string(),
            name: Some("Amigo Fediverse".to_string()),
            url: Some("https://mastodon.social/@amigo".to_string()),
            photo: None,
        }),
        content: Some(EntryContent::Structured {
            text: "O desfecho do artigo sobre Rust 2024.".to_string(),
            html: Some("<p>O desfecho do artigo sobre Rust 2024.</p>".to_string()),
        }),
        category: vec!["rust".to_string(), "dioxus".to_string()],
        indieinabox: Some(IiabExtension {
            network: Some(NetworkOrigin::Activitypub),
            origin_server: Some("mastodon.social".to_string()),
            capabilities: vec![Capability::Reply, Capability::Like, Capability::Repost],
            content_warning: Some("Spoilers sobre Rust 2024".to_string()),
            poll: None,
            reels: None,
        }),
        ..jf2_base()
    }
}

#[test]
fn contrato_do_teko_respeitado_na_versao_fixada() {
    assert_eq!(teko::VERSION, "0.1.0-dev.1");
    teko::contract::check().expect("a versão fixada respeita o contrato do Tekó");
}

#[test]
fn amostra_fediverse_vira_entrada_do_modelo() {
    let entry = entry_from_jf2(amostra_fediverse());

    assert_eq!(entry.id, "https://mastodon.social/@amigo/987654321");
    assert_eq!(
        entry.canonical_url,
        "https://mastodon.social/@amigo/987654321"
    );
    assert_eq!(entry.slug, "987654321");
    assert_eq!(entry.entry_type, EntryType::Note);
    assert_eq!(entry.published_at, "2026-10-06T16:30:00Z");
    assert_eq!(
        entry.summary.as_deref(),
        Some("Alerta de Spoiler sobre o novo framework")
    );
    assert_eq!(entry.body_markdown, "O desfecho do artigo sobre Rust 2024.");
    assert_eq!(entry.tags, vec!["rust".to_string(), "dioxus".to_string()]);

    // Autor é tipo de primeira classe do Tekó (D5).
    assert_eq!(
        entry.author,
        Some(Author {
            name: Some("Amigo Fediverse".to_string()),
            url: Some("https://mastodon.social/@amigo".to_string()),
            photo: None,
        })
    );
    assert_eq!(author_name(&entry), "Amigo Fediverse");
}

#[test]
fn cw_sai_da_extensao_e_vira_campo_do_modelo() {
    let entry = entry_from_jf2(amostra_fediverse());

    // CW de primeira classe (D5): não mora mais no `_indieinabox`.
    assert_eq!(
        entry.content_warning.as_deref(),
        Some("Spoilers sobre Rust 2024")
    );

    // A rede de origem NÃO é campo do modelo: vive na extensão de
    // protocolo e o badge é derivado dela, na borda.
    let ext = iiab_extension(&entry);
    assert_eq!(ext.network, Some(NetworkOrigin::Activitypub));
    assert_eq!(ext.network.as_ref().unwrap().display_badge(), "Fediverse");
    assert_eq!(ext.origin_server.as_deref(), Some("mastodon.social"));
    assert!(ext.can_like() && ext.can_reply() && ext.can_repost());
    // E a extensão serializada não carrega o CW duplicado.
    let bruto = entry.extensions.get("indieinabox").unwrap();
    assert!(bruto.get("content_warning").is_none_or(|v| v.is_null()));
}

#[test]
fn tipos_sao_derivados_das_propriedades() {
    let mut like = jf2_base();
    like.like_of = vec!["https://exemplo.org/post/1".to_string()];
    let entry = entry_from_jf2(like);
    assert_eq!(entry.entry_type, EntryType::Like);
    assert_eq!(
        entry.interaction.like_of,
        vec!["https://exemplo.org/post/1".to_string()]
    );

    let mut repost = jf2_base();
    repost.repost_of = vec!["https://exemplo.org/post/2".to_string()];
    let entry = entry_from_jf2(repost);
    assert_eq!(entry.entry_type, EntryType::Repost);
    assert_eq!(
        entry.interaction.repost_of,
        vec!["https://exemplo.org/post/2".to_string()]
    );

    let mut reply = jf2_base();
    reply.in_reply_to = vec!["https://exemplo.org/post/3".to_string()];
    let entry = entry_from_jf2(reply);
    assert_eq!(entry.entry_type, EntryType::Reply);
    assert_eq!(
        entry.interaction.in_reply_to,
        vec!["https://exemplo.org/post/3".to_string()]
    );

    let mut artigo = jf2_base();
    artigo.name = Some("Um artigo".to_string());
    assert_eq!(entry_from_jf2(artigo).entry_type, EntryType::Article);

    let mut foto = jf2_base();
    foto.photo = vec!["https://exemplo.org/media/gato.png".to_string()];
    let entry = entry_from_jf2(foto);
    assert_eq!(entry.entry_type, EntryType::Photo);
    assert_eq!(entry.attachments.len(), 1);
    assert_eq!(entry.attachments[0].url, "https://exemplo.org/media/gato.png");
    assert_eq!(entry.attachments[0].mime_type, "image/png");
}

#[test]
fn enquete_sobrevive_na_extensao() {
    let mut jf2 = jf2_base();
    jf2.indieinabox = Some(IiabExtension {
        network: Some(NetworkOrigin::MicropubLocal),
        origin_server: Some("lumen.pink".to_string()),
        capabilities: vec![Capability::PollVote],
        content_warning: None,
        poll: Some(Poll::new(
            vec![
                PollOption {
                    title: "Sim".to_string(),
                    votes: 3,
                },
                PollOption {
                    title: "Não".to_string(),
                    votes: 1,
                },
            ],
            false,
        )),
        reels: None,
    });
    let mut entry = entry_from_jf2(jf2);
    let ext = iiab_extension(&entry);
    assert!(ext.can_vote());
    assert_eq!(ext.poll.as_ref().unwrap().total_votes(), 4);

    // A escrita pela vista tipada volta para a extensão da entrada.
    let mut ext = iiab_extension(&entry);
    ext.poll.as_mut().unwrap().options[0].votes += 1;
    set_iiab_extension(&mut entry, ext);
    assert_eq!(
        iiab_extension(&entry).poll.unwrap().options[0].votes,
        4
    );
}

#[test]
fn ida_e_volta_pela_ponte_preserva_o_essencial() {
    let volta = entry_to_jf2(&entry_from_jf2(amostra_fediverse()));
    assert_eq!(
        volta.url.as_deref(),
        Some("https://mastodon.social/@amigo/987654321")
    );
    assert_eq!(volta.author_name(), "Amigo Fediverse");
    assert_eq!(
        volta.content.as_ref().unwrap().as_text(),
        "O desfecho do artigo sobre Rust 2024."
    );
    assert_eq!(volta.category, vec!["rust".to_string(), "dioxus".to_string()]);
    // Na volta ao fio, o CW retorna ao `_indieinabox` e a rede segue lá.
    assert_eq!(
        volta.content_warning(),
        Some("Spoilers sobre Rust 2024")
    );
    assert_eq!(volta.iiab().network, Some(NetworkOrigin::Activitypub));
}

#[test]
fn composicao_nasce_no_modelo() {
    let nota = compose_note("Olá IndieWeb com #muiraquita!");
    assert_eq!(nota.entry_type, EntryType::Note);
    assert_eq!(nota.body_markdown, "Olá IndieWeb com #muiraquita!");
    assert_eq!(nota.tags, vec!["muiraquita".to_string()]);
    // Rascunho: quem atribui id, URL e data é o servidor.
    assert!(nota.id.is_empty() && nota.canonical_url.is_empty());

    let artigo = compose_article("Meu Artigo", "Conteúdo.");
    assert_eq!(artigo.entry_type, EntryType::Article);
    assert_eq!(artigo.title.as_deref(), Some("Meu Artigo"));

    let resposta = compose_reply("https://exemplo.org/post/1", "Concordo.");
    assert_eq!(resposta.entry_type, EntryType::Reply);
    assert_eq!(
        resposta.interaction.in_reply_to,
        vec!["https://exemplo.org/post/1".to_string()]
    );
}

#[test]
fn payload_micropub_sai_do_modelo_com_syndicate_to_no_pedido() {
    let mut entry = compose_note("Nota com #teko");
    entry.title = Some("Nota E2E".to_string());
    entry.content_warning = Some("Alerta de teste".to_string());
    set_iiab_extension(
        &mut entry,
        IiabExtension {
            poll: Some(Poll::new(
                vec![PollOption {
                    title: "Sim".to_string(),
                    votes: 0,
                }],
                false,
            )),
            ..Default::default()
        },
    );

    let payload = micropub_payload(&entry, &["https://fediverse.example/@lumen".to_string()]);
    assert_eq!(payload["type"], serde_json::json!(["h-entry"]));
    let props = payload["properties"].as_object().unwrap();
    assert_eq!(props["content"], serde_json::json!(["Nota com #teko"]));
    assert_eq!(props["name"], serde_json::json!(["Nota E2E"]));
    assert_eq!(props["category"], serde_json::json!(["teko"]));
    assert_eq!(
        props["_indieinabox_cw"],
        serde_json::json!(["Alerta de teste"])
    );
    assert!(props.contains_key("_indieinabox_poll"));
    // D2: syndicate-to é do pedido, não da entrada.
    assert_eq!(
        props["mp-syndicate-to"],
        serde_json::json!(["https://fediverse.example/@lumen"])
    );

    let sem_destino = micropub_payload(&entry, &[]);
    assert!(
        !sem_destino["properties"]
            .as_object()
            .unwrap()
            .contains_key("mp-syndicate-to")
    );
}

#[test]
fn titulo_de_exibicao_sobre_o_modelo() {
    let mut entry: UniversalEntry = entry_from_jf2(amostra_fediverse());
    // Sem título: cai para o summary.
    assert_eq!(
        display_title(&entry),
        "Alerta de Spoiler sobre o novo framework"
    );
    entry.summary = None;
    assert_eq!(
        display_title(&entry),
        "O desfecho do artigo sobre Rust 2024."
    );
    entry.title = Some("Título".to_string());
    assert_eq!(display_title(&entry), "Título");
}

#[test]
fn slug_cai_para_o_id_quando_a_url_canonica_e_vazia() {
    let mut jf2 = jf2_base();
    jf2.uid = Some("https://exemplo.org/posts/ola-mundo".to_string());
    jf2.url = Some(String::new());
    let entry = entry_from_jf2(jf2);
    assert_eq!(entry.canonical_url, "");
    assert_eq!(entry.slug, "ola-mundo");
}

#[test]
fn volta_ao_fio_preserva_uid_data_e_foto() {
    let volta = entry_to_jf2(&entry_from_jf2(amostra_fediverse()));
    assert_eq!(
        volta.uid.as_deref(),
        Some("https://mastodon.social/@amigo/987654321")
    );
    assert_eq!(volta.published.as_deref(), Some("2026-10-06T16:30:00Z"));

    let mut foto = jf2_base();
    foto.photo = vec!["https://exemplo.org/media/gato.png".to_string()];
    let volta_foto = entry_to_jf2(&entry_from_jf2(foto));
    assert_eq!(
        volta_foto.photo,
        vec!["https://exemplo.org/media/gato.png".to_string()]
    );
}

#[test]
fn extensao_sem_cw_sobrevive_a_volta() {
    let mut jf2 = jf2_base();
    jf2.indieinabox = Some(IiabExtension {
        network: Some(NetworkOrigin::Twtxt),
        origin_server: Some("txt.2lp.in".to_string()),
        capabilities: vec![Capability::Like],
        content_warning: None,
        poll: None,
        reels: None,
    });
    let volta = entry_to_jf2(&entry_from_jf2(jf2));
    assert_eq!(volta.iiab().network, Some(NetworkOrigin::Twtxt));
    assert_eq!(volta.content_warning(), None);
}

#[test]
fn titulo_de_exibicao_trunca_corpo_longo() {
    let corpo80 = "a".repeat(80);
    let entrada = compose_note(corpo80.clone());
    assert_eq!(display_title(&entrada), corpo80);

    let corpo81 = "b".repeat(81);
    let entrada = compose_note(corpo81);
    assert_eq!(display_title(&entrada), format!("{}...", "b".repeat(80)));
}

#[test]
fn payload_omite_interacoes_vazias_e_inclui_as_presentes() {
    let nota = compose_note("Nota simples");
    let payload = micropub_payload(&nota, &[]);
    let props = payload["properties"].as_object().unwrap();
    for chave in [
        "in-reply-to",
        "like-of",
        "repost-of",
        "photo",
        "name",
        "_indieinabox_cw",
        "_indieinabox_poll",
    ] {
        assert!(!props.contains_key(chave), "payload não devia ter {chave}");
    }

    let mut alvo = compose_reply("https://exemplo.org/post/1", "Resposta");
    alvo.interaction.like_of = vec!["https://exemplo.org/post/2".to_string()];
    alvo.interaction.repost_of = vec!["https://exemplo.org/post/3".to_string()];
    let payload = micropub_payload(&alvo, &[]);
    let props = payload["properties"].as_object().unwrap();
    assert_eq!(
        props["in-reply-to"],
        serde_json::json!(["https://exemplo.org/post/1"])
    );
    assert_eq!(
        props["like-of"],
        serde_json::json!(["https://exemplo.org/post/2"])
    );
    assert_eq!(
        props["repost-of"],
        serde_json::json!(["https://exemplo.org/post/3"])
    );
}

#[test]
fn payload_photo_so_com_anexo_de_imagem() {
    let anexo = |kind: MediaKind, url: &str, mime: &str| MediaAttachment {
        kind,
        url: url.to_string(),
        mime_type: mime.to_string(),
        alt_text: None,
        width: None,
        height: None,
        duration_secs: None,
        sha256: None,
        blurhash: None,
    };

    let mut com_audio = compose_note("Nota com áudio");
    com_audio.attachments.push(anexo(
        MediaKind::Audio,
        "https://exemplo.org/audio.mp3",
        "audio/mpeg",
    ));
    let payload = micropub_payload(&com_audio, &[]);
    assert!(
        !payload["properties"]
            .as_object()
            .unwrap()
            .contains_key("photo")
    );

    let mut com_foto = compose_note("Nota com foto");
    com_foto.attachments.push(anexo(
        MediaKind::Image,
        "https://exemplo.org/foto.jpg",
        "image/jpeg",
    ));
    let payload = micropub_payload(&com_foto, &[]);
    assert_eq!(
        payload["properties"]["photo"],
        serde_json::json!(["https://exemplo.org/foto.jpg"])
    );
}

//! A ponte JF2↔UniversalEntry (spec 03, decisão D5).
//!
//! JF2 é o formato de fio do Microsub; o modelo interno do Muiraquitã é
//! o `UniversalEntry` do Tekó. A tradução mora aqui, no consumidor — o
//! Tekó não conhece JF2.
//!
//! O que é do protocolo IndieInABox (rede de origem, servidor de
//! origem, capabilities, enquete, reels) viaja em `extensions`, sob a
//! chave [`EXTENSION_KEY`], e é lido pela vista tipada
//! [`iiab_extension`]. O aviso de conteúdo, não: é campo de primeira
//! classe do modelo (`content_warning`, D5) — a ponte o promove na
//! entrada e o devolve à extensão na saída para o fio.

use std::collections::BTreeMap;

use teko::{EntryType, InteractionContext, MediaAttachment, MediaKind, UniversalEntry, Visibility};

use crate::iiab::{IiabExtension, extract_hashtags};
use crate::jf2::{AuthorCard, EntryContent, Jf2Entry};

/// Chave da extensão IndieInABox dentro de `UniversalEntry.extensions`.
pub const EXTENSION_KEY: &str = "indieinabox";

fn derive_type(jf2: &Jf2Entry) -> EntryType {
    if !jf2.like_of.is_empty() {
        EntryType::Like
    } else if !jf2.repost_of.is_empty() {
        EntryType::Repost
    } else if !jf2.in_reply_to.is_empty() {
        EntryType::Reply
    } else if jf2.name.as_ref().is_some_and(|n| !n.trim().is_empty()) {
        EntryType::Article
    } else if !jf2.photo.is_empty() {
        EntryType::Photo
    } else {
        EntryType::Note
    }
}

/// O slug vem da cauda do caminho da URL canônica — a mesma cauda que
/// o servidor usou ao publicar a entrada.
fn derive_slug(canonical_url: &str, id: &str) -> String {
    let tail = canonical_url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .or_else(|| id.trim_end_matches('/').rsplit('/').next())
        .unwrap_or("");
    let slug: String = tail
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "entrada".to_string()
    } else {
        slug.to_string()
    }
}

/// Heurística de borda: o JF2 entrega a foto como URL pura, sem mime;
/// o tipo é inferido da extensão do caminho.
fn image_mime(url: &str) -> String {
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or(url)
        .to_ascii_lowercase();
    if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".gif") {
        "image/gif"
    } else if path.ends_with(".webp") {
        "image/webp"
    } else if path.ends_with(".avif") {
        "image/avif"
    } else {
        "image/jpeg"
    }
    .to_string()
}

/// Traduz uma entrada do fio (JF2) para o modelo interno.
pub fn entry_from_jf2(jf2: Jf2Entry) -> UniversalEntry {
    let id = jf2
        .uid
        .clone()
        .or_else(|| jf2.url.clone())
        .unwrap_or_default();
    let canonical_url = jf2
        .url
        .clone()
        .or_else(|| jf2.uid.clone())
        .unwrap_or_default();
    let entry_type = derive_type(&jf2);

    // O CW sai da extensão e vira campo do modelo (D5); o restante do
    // `_indieinabox` segue como extensão de protocolo.
    let mut ext = jf2.indieinabox.clone().unwrap_or_default();
    let content_warning = ext.content_warning.take();
    let mut extensions = BTreeMap::new();
    if jf2.indieinabox.is_some()
        && let Ok(value) = serde_json::to_value(&ext)
    {
        extensions.insert(EXTENSION_KEY.to_string(), value);
    }

    UniversalEntry {
        id: id.clone(),
        slug: derive_slug(&canonical_url, &id),
        canonical_url,
        entry_type,
        visibility: Visibility::Public,
        published_at: jf2.published.clone().unwrap_or_default(),
        updated_at: None,
        language: "pt-BR".to_string(),
        title: jf2.name.clone(),
        summary: jf2.summary.clone(),
        body_markdown: jf2
            .content
            .as_ref()
            .map(|c| c.as_text().to_string())
            .unwrap_or_default(),
        tags: jf2.category.clone(),
        wikilinks: vec![],
        attachments: jf2
            .photo
            .iter()
            .map(|url| MediaAttachment {
                kind: MediaKind::Image,
                url: url.clone(),
                mime_type: image_mime(url),
                alt_text: None,
                width: None,
                height: None,
                duration_secs: None,
                sha256: None,
                blurhash: None,
            })
            .collect(),
        interaction: InteractionContext {
            in_reply_to: jf2.in_reply_to.clone(),
            like_of: jf2.like_of.clone(),
            repost_of: jf2.repost_of.clone(),
            ..Default::default()
        },
        location: None,
        metadata: Default::default(),
        author: jf2.author.as_ref().map(|a| teko::Author {
            name: a.name.clone(),
            url: a.url.clone(),
            photo: a.photo.clone(),
        }),
        content_warning,
        syndicated: vec![],
        extensions,
    }
}

/// Traduz o modelo interno de volta para o fio (JF2): o CW retorna ao
/// `_indieinabox`, onde o formato o espera.
pub fn entry_to_jf2(entry: &UniversalEntry) -> Jf2Entry {
    let mut ext = iiab_extension(entry);
    if entry.content_warning.is_some() {
        ext.content_warning = entry.content_warning.clone();
    }
    let has_ext =
        entry.extensions.contains_key(EXTENSION_KEY) || entry.content_warning.is_some();
    Jf2Entry {
        entry_type: "entry".to_string(),
        uid: (!entry.id.is_empty()).then(|| entry.id.clone()),
        url: (!entry.canonical_url.is_empty()).then(|| entry.canonical_url.clone()),
        published: (!entry.published_at.is_empty()).then(|| entry.published_at.clone()),
        name: entry.title.clone(),
        summary: entry.summary.clone(),
        author: entry.author.as_ref().map(|a| AuthorCard {
            card_type: "card".to_string(),
            name: a.name.clone(),
            url: a.url.clone(),
            photo: a.photo.clone(),
        }),
        content: if entry.body_markdown.is_empty() {
            None
        } else {
            Some(EntryContent::Plain(entry.body_markdown.clone()))
        },
        category: entry.tags.clone(),
        in_reply_to: entry.interaction.in_reply_to.clone(),
        like_of: entry.interaction.like_of.clone(),
        repost_of: entry.interaction.repost_of.clone(),
        photo: entry
            .attachments
            .iter()
            .filter(|a| a.kind == MediaKind::Image)
            .map(|a| a.url.clone())
            .collect(),
        indieinabox: has_ext.then_some(ext),
    }
}

/// A vista tipada da extensão IndieInABox da entrada — badge,
/// capabilities, enquete e reels são lidos dela, na borda.
pub fn iiab_extension(entry: &UniversalEntry) -> IiabExtension {
    entry
        .extensions
        .get(EXTENSION_KEY)
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

/// Grava a extensão IndieInABox na entrada; a extensão vazia remove a
/// chave, para o modelo não carregar protocolo que não existe.
pub fn set_iiab_extension(entry: &mut UniversalEntry, ext: IiabExtension) {
    if ext == IiabExtension::default() {
        entry.extensions.remove(EXTENSION_KEY);
    } else if let Ok(value) = serde_json::to_value(&ext) {
        entry.extensions.insert(EXTENSION_KEY.to_string(), value);
    }
}

/// Título de exibição: título, senão resumo, senão o começo do corpo.
pub fn display_title(entry: &UniversalEntry) -> String {
    if let Some(title) = &entry.title
        && !title.trim().is_empty()
    {
        return title.clone();
    }
    if let Some(summary) = &entry.summary
        && !summary.trim().is_empty()
    {
        return summary.clone();
    }
    let text = entry.body_markdown.trim();
    if text.chars().count() > 80 {
        let truncated: String = text.chars().take(80).collect();
        format!("{}...", truncated)
    } else if text.is_empty() {
        "Sem título".to_string()
    } else {
        text.to_string()
    }
}

/// Nome de exibição do autor, com o mesmo fallback do formato de fio.
pub fn author_name(entry: &UniversalEntry) -> &str {
    entry
        .author
        .as_ref()
        .and_then(|a| a.name.as_deref())
        .unwrap_or("Desconhecido")
}

fn compose_base(entry_type: EntryType, content: String) -> UniversalEntry {
    let tags = extract_hashtags(&content);
    UniversalEntry {
        id: String::new(),
        slug: String::new(),
        canonical_url: String::new(),
        entry_type,
        visibility: Visibility::Public,
        published_at: String::new(),
        updated_at: None,
        language: "pt-BR".to_string(),
        title: None,
        summary: None,
        body_markdown: content,
        tags,
        wikilinks: vec![],
        attachments: vec![],
        interaction: Default::default(),
        location: None,
        metadata: Default::default(),
        author: None,
        content_warning: None,
        syndicated: vec![],
        extensions: BTreeMap::new(),
    }
}

/// Nota nova a publicar. Id, URL e data são do servidor: o rascunho
/// nasce sem eles.
pub fn compose_note(content: impl Into<String>) -> UniversalEntry {
    compose_base(EntryType::Note, content.into())
}

/// Artigo novo a publicar, com título.
pub fn compose_article(title: impl Into<String>, content: impl Into<String>) -> UniversalEntry {
    let mut entry = compose_base(EntryType::Article, content.into());
    entry.title = Some(title.into());
    entry
}

/// Resposta nova a publicar, apontando para o alvo.
pub fn compose_reply(target: impl Into<String>, content: impl Into<String>) -> UniversalEntry {
    let mut entry = compose_base(EntryType::Reply, content.into());
    entry.interaction.in_reply_to = vec![target.into()];
    entry
}

/// Serializa a entrada como payload Micropub (JSON `h-entry`), no
/// formato que o servidor espera. `syndicate_to` é intenção do ato de
/// publicar (D2): parâmetro do pedido, nunca campo da entrada.
pub fn micropub_payload(entry: &UniversalEntry, syndicate_to: &[String]) -> serde_json::Value {
    let mut props = serde_json::Map::new();
    props.insert(
        "content".to_string(),
        serde_json::json!([entry.body_markdown]),
    );
    if let Some(name) = &entry.title
        && !name.trim().is_empty()
    {
        props.insert("name".to_string(), serde_json::json!([name]));
    }
    if !entry.interaction.in_reply_to.is_empty() {
        props.insert(
            "in-reply-to".to_string(),
            serde_json::json!(entry.interaction.in_reply_to),
        );
    }
    if !entry.interaction.like_of.is_empty() {
        props.insert(
            "like-of".to_string(),
            serde_json::json!(entry.interaction.like_of),
        );
    }
    if !entry.interaction.repost_of.is_empty() {
        props.insert(
            "repost-of".to_string(),
            serde_json::json!(entry.interaction.repost_of),
        );
    }
    if !entry.tags.is_empty() {
        props.insert("category".to_string(), serde_json::json!(entry.tags));
    }
    let photos: Vec<&String> = entry
        .attachments
        .iter()
        .filter(|a| a.kind == MediaKind::Image)
        .map(|a| &a.url)
        .collect();
    if !photos.is_empty() {
        props.insert("photo".to_string(), serde_json::json!(photos));
    }
    if !syndicate_to.is_empty() {
        props.insert(
            "mp-syndicate-to".to_string(),
            serde_json::json!(syndicate_to),
        );
    }
    if let Some(cw) = &entry.content_warning {
        props.insert("_indieinabox_cw".to_string(), serde_json::json!([cw]));
    }
    if let Some(poll) = &iiab_extension(entry).poll {
        props.insert("_indieinabox_poll".to_string(), serde_json::json!(poll));
    }
    serde_json::json!({
        "type": ["h-entry"],
        "properties": props,
    })
}

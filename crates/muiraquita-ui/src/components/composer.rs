use dioxus::prelude::*;
use muiraquita_domain::bridge::{
    compose_article, compose_note, compose_reply, set_iiab_extension,
};
use muiraquita_domain::iiab::{IiabExtension, Poll, PollOption};
use muiraquita_domain::{EntryType, UniversalEntry};

#[component]
pub fn Composer(on_publish: EventHandler<UniversalEntry>) -> Element {
    let mut selected_kind = use_signal(|| EntryType::Note);
    let mut content = use_signal(String::new);
    let mut title = use_signal(String::new);
    let mut reply_to = use_signal(String::new);
    let mut cw_text = use_signal(String::new);
    let mut has_cw = use_signal(|| false);

    // Poll builder
    let mut has_poll = use_signal(|| false);
    let mut poll_opt_1 = use_signal(|| "Opção 1".to_string());
    let mut poll_opt_2 = use_signal(|| "Opção 2".to_string());

    let can_submit = !content.read().trim().is_empty();

    let submit_handler = move |_| {
        let text = content.read().clone();
        if text.trim().is_empty() {
            return;
        }

        // A composição nasce no modelo interno (spec 03): o CW é
        // campo da entrada e a enquete vai na extensão IndieInABox.
        let mut entry = match *selected_kind.read() {
            EntryType::Article => {
                let t = title.read().clone();
                compose_article(t, text)
            }
            EntryType::Reply => {
                let target = reply_to.read().clone();
                compose_reply(target, text)
            }
            _ => compose_note(text),
        };

        if *has_cw.read() && !cw_text.read().trim().is_empty() {
            entry.content_warning = Some(cw_text.read().trim().to_string());
        }

        if *has_poll.read() {
            let poll = Poll::new(
                vec![
                    PollOption {
                        title: poll_opt_1.read().clone(),
                        votes: 0,
                    },
                    PollOption {
                        title: poll_opt_2.read().clone(),
                        votes: 0,
                    },
                ],
                false,
            );
            set_iiab_extension(
                &mut entry,
                IiabExtension {
                    poll: Some(poll),
                    ..Default::default()
                },
            );
        }

        on_publish.call(entry);
        content.set(String::new());
        title.set(String::new());
        reply_to.set(String::new());
        cw_text.set(String::new());
        has_cw.set(false);
        has_poll.set(false);
    };

    rsx! {
        div { class: "composer-box",
            h2 { class: "composer-title", "✍️ Compor Post (Micropub)" }

            // Kind selector tabs
            div { class: "composer-tabs",
                button {
                    class: if *selected_kind.read() == EntryType::Note { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| selected_kind.set(EntryType::Note),
                    "💬 Nota"
                }
                button {
                    class: if *selected_kind.read() == EntryType::Article { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| selected_kind.set(EntryType::Article),
                    "📄 Artigo"
                }
                button {
                    class: if *selected_kind.read() == EntryType::Reply { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| selected_kind.set(EntryType::Reply),
                    "↩️ Resposta"
                }
            }

            // Article title input
            if *selected_kind.read() == EntryType::Article {
                div { class: "composer-field",
                    input {
                        class: "input-field",
                        r#type: "text",
                        placeholder: "Título do Artigo...",
                        value: "{title}",
                        oninput: move |e| title.set(e.value()),
                    }
                }
            }

            // Reply target URL input
            if *selected_kind.read() == EntryType::Reply {
                div { class: "composer-field",
                    input {
                        class: "input-field",
                        r#type: "url",
                        placeholder: "URL do post original para responder (in-reply-to)...",
                        value: "{reply_to}",
                        oninput: move |e| reply_to.set(e.value()),
                    }
                }
            }

            // Content textarea
            div { class: "composer-field",
                textarea {
                    class: "composer-textarea",
                    placeholder: "O que você está pensando? (#hashtags são indexadas automaticamente)...",
                    rows: 4,
                    value: "{content}",
                    oninput: move |e| content.set(e.value()),
                }
            }

            // Options: CW & Poll
            div { class: "composer-options",
                label { class: "checkbox-label",
                    input {
                        r#type: "checkbox",
                        checked: *has_cw.read(),
                        onchange: move |_| has_cw.toggle(),
                    }
                    "⚠️ Content Warning"
                }
                label { class: "checkbox-label",
                    input {
                        r#type: "checkbox",
                        checked: *has_poll.read(),
                        onchange: move |_| has_poll.toggle(),
                    }
                    "📊 Enquete (IIAB)"
                }
            }

            // CW input
            if *has_cw.read() {
                div { class: "composer-field",
                    input {
                        class: "input-field cw-input",
                        r#type: "text",
                        placeholder: "Motivo do aviso (ex: Spoilers, Política, etc.)...",
                        value: "{cw_text}",
                        oninput: move |e| cw_text.set(e.value()),
                    }
                }
            }

            // Poll input fields
            if *has_poll.read() {
                div { class: "composer-poll-builder",
                    input {
                        class: "input-field",
                        r#type: "text",
                        placeholder: "Opção 1...",
                        value: "{poll_opt_1}",
                        oninput: move |e| poll_opt_1.set(e.value()),
                    }
                    input {
                        class: "input-field",
                        r#type: "text",
                        placeholder: "Opção 2...",
                        value: "{poll_opt_2}",
                        oninput: move |e| poll_opt_2.set(e.value()),
                    }
                }
            }

            // Submit Button
            div { class: "composer-actions",
                button {
                    class: "btn-primary",
                    disabled: !can_submit,
                    onclick: submit_handler,
                    "🚀 Publicar na IndieWeb"
                }
            }
        }
    }
}

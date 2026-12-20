use async_trait::async_trait;
use muiraquita_domain::bridge::{entry_from_jf2, iiab_extension, set_iiab_extension};
use muiraquita_domain::iiab::{Capability, IiabExtension, NetworkOrigin, Poll, PollOption};
use muiraquita_domain::indieauth::{AuthSession, IndieAuthEndpoints, PkcePair};
use muiraquita_domain::jf2::{AuthorCard, EntryContent, Jf2Entry};
use muiraquita_domain::microsub::{
    Channel, ChannelsResponse, InteractionType, MicrosubRequest, Paging, TimelinePage,
};
use muiraquita_domain::ports::{
    AppConfig, AuthPort, DomainError, MicropubPort, MicrosubPort, StoragePort,
};
use muiraquita_domain::{Author, UniversalEntry};
use std::sync::{Arc, Mutex};
use url::Url;

/// Fake in-memory para testes e modo demonstração VDNKh (GOST Seção 12)
#[derive(Clone, Default)]
pub struct FakeSocialStore {
    pub channels: Arc<Mutex<Vec<Channel>>>,
    pub entries: Arc<Mutex<Vec<UniversalEntry>>>,
    pub session: Arc<Mutex<Option<AuthSession>>>,
    pub config: Arc<Mutex<AppConfig>>,
}

impl FakeSocialStore {
    /// Inicializa o repositório em memória com dados realistas do IndieInABox
    pub fn seeded() -> Self {
        let channels = vec![
            Channel::new("timeline", "Linha do Tempo"),
            Channel::new("notifications", "Notificações"),
            Channel::new("fediverse", "Fediverse (Mastodon)"),
            Channel::new("twtxt", "Twtxt Microblog"),
        ];

        let entries_jf2: Vec<Jf2Entry> = vec![
            // 1. Post com Enquete nativa (IIAB Poll)
            Jf2Entry {
                entry_type: "entry".to_string(),
                uid: Some("https://lumen.pink/notes/enquete-muiraquita".to_string()),
                url: Some("https://lumen.pink/notes/enquete-muiraquita".to_string()),
                published: Some("2026-10-06T18:00:00Z".to_string()),
                name: None,
                summary: None,
                author: Some(AuthorCard {
                    card_type: "card".to_string(),
                    name: Some("Lumen Pink".to_string()),
                    url: Some("https://lumen.pink".to_string()),
                    photo: Some("https://lumen.pink/avatar.png".to_string()),
                }),
                content: Some(EntryContent::Structured {
                    text: "Qual é a sua funcionalidade favorita do ecossistema IndieInABox?".to_string(),
                    html: Some("<p>Qual é a sua funcionalidade favorita do ecossistema IndieInABox?</p>".to_string()),
                }),
                category: vec!["indieinabox".to_string(), "enquete".to_string()],
                in_reply_to: vec![],
                like_of: vec![],
                repost_of: vec![],
                photo: vec![],
                indieinabox: Some(IiabExtension {
                    network: Some(NetworkOrigin::MicropubLocal),
                    origin_server: Some("lumen.pink".to_string()),
                    capabilities: vec![Capability::Reply, Capability::Like, Capability::PollVote],
                    content_warning: None,
                    poll: Some(Poll {
                        multiple_choice: false,
                        options: vec![
                            PollOption { title: "Microsub estendido com Polls e CW".to_string(), votes: 34 },
                            PollOption { title: "Ponte com ATProto e Nostr".to_string(), votes: 19 },
                            PollOption { title: "Composição estática ultrarrápida".to_string(), votes: 27 },
                        ],
                    }),
                    reels: None,
                }),
            },
            // 2. Post com Content Warning (CW) do Fediverse
            Jf2Entry {
                entry_type: "entry".to_string(),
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
                    text: "O desfecho do artigo sobre Rust 2024 e Dioxus 0.8 mostra que a reatividade por signals supera qualquer abordagem antiga!".to_string(),
                    html: Some("<p>O desfecho do artigo sobre Rust 2024 e Dioxus 0.8 mostra que a reatividade por signals supera qualquer abordagem antiga!</p>".to_string()),
                }),
                category: vec!["rust".to_string(), "dioxus".to_string()],
                in_reply_to: vec![],
                like_of: vec![],
                repost_of: vec![],
                photo: vec![],
                indieinabox: Some(IiabExtension {
                    network: Some(NetworkOrigin::Activitypub),
                    origin_server: Some("mastodon.social".to_string()),
                    capabilities: vec![Capability::Reply, Capability::Like, Capability::Repost],
                    content_warning: Some("Spoilers sobre Rust 2024".to_string()),
                    poll: None,
                    reels: None,
                }),
            },
            // 3. Post Twtxt Microblog com hashtags
            Jf2Entry {
                entry_type: "entry".to_string(),
                uid: Some("https://txt.2lp.in/twtxt.txt#item3".to_string()),
                url: Some("https://txt.2lp.in/".to_string()),
                published: Some("2026-10-06T15:10:00Z".to_string()),
                name: None,
                summary: None,
                author: Some(AuthorCard {
                    card_type: "card".to_string(),
                    name: Some("Travesti na TI".to_string()),
                    url: Some("https://travesti.2lp.in/pt/".to_string()),
                    photo: None,
                }),
                content: Some(EntryContent::Plain(
                    "Construindo ferramentas autônomas na web aberta com #indieweb e #muiraquita! Viva o software livre.".to_string(),
                )),
                category: vec!["indieweb".to_string(), "muiraquita".to_string()],
                in_reply_to: vec![],
                like_of: vec![],
                repost_of: vec![],
                photo: vec![],
                indieinabox: Some(IiabExtension {
                    network: Some(NetworkOrigin::Twtxt),
                    origin_server: Some("txt.2lp.in".to_string()),
                    capabilities: vec![Capability::Like],
                    content_warning: None,
                    poll: None,
                    reels: None,
                }),
            },
        ];

        // As sementes nascem na forma do fio (JF2), como um servidor
        // Microsub entregaria, e entram no store já traduzidas para o
        // modelo interno, pela ponte (spec 03).
        let entries: Vec<UniversalEntry> =
            entries_jf2.into_iter().map(entry_from_jf2).collect();

        let default_config = AppConfig {
            default_me: Some("https://lumen.pink/".to_string()),
            client_id: "https://muiraquita.2lp.in/".to_string(),
            redirect_uri: "https://muiraquita.2lp.in/callback".to_string(),
            theme: "dark".to_string(),
            auto_refresh_seconds: 60,
        };

        Self {
            channels: Arc::new(Mutex::new(channels)),
            entries: Arc::new(Mutex::new(entries)),
            session: Arc::new(Mutex::new(None)),
            config: Arc::new(Mutex::new(default_config)),
        }
    }
}

#[async_trait]
impl AuthPort for FakeSocialStore {
    async fn discover_endpoints(&self, me: &Url) -> Result<IndieAuthEndpoints, DomainError> {
        Ok(IndieAuthEndpoints {
            me: me.clone(),
            authorization_endpoint: Url::parse("https://indieauth.com/auth").unwrap(),
            token_endpoint: Url::parse("https://tokens.indieauth.com/token").unwrap(),
            micropub_endpoint: Some(Url::parse("https://lumen.pink/micropub").unwrap()),
            microsub_endpoint: Some(Url::parse("https://lumen.pink/microsub").unwrap()),
        })
    }

    async fn exchange_code(
        &self,
        _token_endpoint: &Url,
        _code: &str,
        me: &Url,
        _redirect_uri: &Url,
        _client_id: &Url,
        _pkce: &PkcePair,
    ) -> Result<AuthSession, DomainError> {
        let session = AuthSession::new(
            me.clone(),
            "fake-access-token-12345".to_string(),
            vec![
                "create".to_string(),
                "channels".to_string(),
                "read".to_string(),
            ],
            Some(Url::parse("https://lumen.pink/microsub").unwrap()),
            Some(Url::parse("https://lumen.pink/micropub").unwrap()),
        );

        let mut lock = self.session.lock().unwrap();
        *lock = Some(session.clone());
        Ok(session)
    }
}

#[async_trait]
impl MicrosubPort for FakeSocialStore {
    async fn get_channels(
        &self,
        _endpoint: &Url,
        _token: &str,
    ) -> Result<ChannelsResponse, DomainError> {
        let channels = self.channels.lock().unwrap().clone();
        Ok(ChannelsResponse { channels })
    }

    async fn get_timeline(
        &self,
        _endpoint: &Url,
        _token: &str,
        _req: &MicrosubRequest,
    ) -> Result<TimelinePage, DomainError> {
        let items = self.entries.lock().unwrap().clone();
        Ok(TimelinePage {
            items,
            paging: Some(Paging {
                after: Some("fake-cursor-after".to_string()),
                before: None,
            }),
        })
    }

    async fn send_action(
        &self,
        _endpoint: &Url,
        _token: &str,
        req: &MicrosubRequest,
    ) -> Result<(), DomainError> {
        if let MicrosubRequest::Interact {
            interaction_type: InteractionType::PollVote,
            url,
            poll_option: Some(opt_idx),
            ..
        } = req
        {
            let mut lock = self.entries.lock().unwrap();
            if let Some(entry) = lock.iter_mut().find(|e| e.canonical_url == *url) {
                let mut ext = iiab_extension(entry);
                if let Some(poll) = ext.poll.as_mut()
                    && let Some(opt) = poll.options.get_mut(*opt_idx)
                {
                    opt.votes += 1;
                }
                set_iiab_extension(entry, ext);
            }
        }
        Ok(())
    }
}

#[async_trait]
impl MicropubPort for FakeSocialStore {
    async fn create_post(
        &self,
        _endpoint: &Url,
        _token: &str,
        entry: &UniversalEntry,
        _syndicate_to: &[String],
    ) -> Result<Option<String>, DomainError> {
        let timestamp = chrono::Utc::now().timestamp();
        let new_url = format!("https://lumen.pink/notes/{timestamp}");

        // O fake faz o papel do servidor: atribui id, URL, data e
        // autor, e marca a origem local na extensão. CW e enquete já
        // vêm na entrada composta (CW no modelo, enquete na extensão).
        let mut stored = entry.clone();
        stored.id = new_url.clone();
        stored.canonical_url = new_url.clone();
        stored.slug = timestamp.to_string();
        stored.published_at = chrono::Utc::now().to_rfc3339();
        stored.author = Some(Author {
            name: Some("Lumen Pink".to_string()),
            url: Some("https://lumen.pink".to_string()),
            photo: None,
        });
        let mut ext = iiab_extension(&stored);
        ext.network = Some(NetworkOrigin::MicropubLocal);
        ext.origin_server = Some("lumen.pink".to_string());
        ext.capabilities = vec![Capability::Like, Capability::Reply];
        set_iiab_extension(&mut stored, ext);

        let mut lock = self.entries.lock().unwrap();
        lock.insert(0, stored);

        Ok(Some(new_url))
    }
}

#[async_trait]
impl StoragePort for FakeSocialStore {
    async fn load_session(&self) -> Result<Option<AuthSession>, DomainError> {
        Ok(self.session.lock().unwrap().clone())
    }

    async fn save_session(&self, session: &AuthSession) -> Result<(), DomainError> {
        *self.session.lock().unwrap() = Some(session.clone());
        Ok(())
    }

    async fn clear_session(&self) -> Result<(), DomainError> {
        *self.session.lock().unwrap() = None;
        Ok(())
    }

    async fn load_config(&self) -> Result<AppConfig, DomainError> {
        Ok(self.config.lock().unwrap().clone())
    }

    async fn save_config(&self, config: &AppConfig) -> Result<(), DomainError> {
        *self.config.lock().unwrap() = config.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use muiraquita_domain::bridge::{compose_note, display_title};

    #[tokio::test]
    async fn test_fake_timeline_and_poll_vote() {
        let store = FakeSocialStore::seeded();
        let dummy_url = Url::parse("https://lumen.pink/microsub").unwrap();

        // 1. Get channels
        let channels = store.get_channels(&dummy_url, "token").await.unwrap();
        assert_eq!(channels.channels.len(), 4);

        // 2. Get timeline
        let req = MicrosubRequest::Timeline {
            channel: "timeline".to_string(),
            after: None,
            before: None,
            limit: None,
        };
        let timeline = store.get_timeline(&dummy_url, "token", &req).await.unwrap();
        assert_eq!(timeline.items.len(), 3);

        let poll_entry = &timeline.items[0];
        let poll = iiab_extension(poll_entry).poll.unwrap();
        let votes_before = poll.options[0].votes;

        // 3. Vote on option 0
        let vote_req = MicrosubRequest::Interact {
            interaction_type: InteractionType::PollVote,
            url: poll_entry.canonical_url.clone(),
            content: None,
            poll_option: Some(0),
        };
        store
            .send_action(&dummy_url, "token", &vote_req)
            .await
            .unwrap();

        // 4. Verify vote count incremented in-memory
        let timeline_after = store.get_timeline(&dummy_url, "token", &req).await.unwrap();
        let poll_after = iiab_extension(&timeline_after.items[0]).poll.unwrap();
        assert_eq!(poll_after.options[0].votes, votes_before + 1);
    }

    #[tokio::test]
    async fn test_fake_micropub_post_creation() {
        let store = FakeSocialStore::seeded();
        let dummy_url = Url::parse("https://lumen.pink/micropub").unwrap();

        let entry = compose_note("Testando nova nota com #muiraquita!");
        let created_url = store
            .create_post(&dummy_url, "token", &entry, &[])
            .await
            .unwrap();
        assert!(created_url.is_some());

        let req = MicrosubRequest::Timeline {
            channel: "timeline".to_string(),
            after: None,
            before: None,
            limit: None,
        };
        let timeline = store.get_timeline(&dummy_url, "token", &req).await.unwrap();
        assert_eq!(timeline.items.len(), 4);
        assert_eq!(
            display_title(&timeline.items[0]),
            "Testando nova nota com #muiraquita!"
        );
    }
}

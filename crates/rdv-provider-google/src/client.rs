//! Client HTTP de l'API Google Calendar v3.

use std::sync::Arc;

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use rdv_core::ports::{CalendarProvider, EventChange, ProviderError, SyncBatch, SyncCursor};
use rdv_core::{Account, Calendar, CalendarId, Event, EventDraft, EventId, ProviderKind};
use reqwest::{RequestBuilder, Response, StatusCode};
use serde::Deserialize;
use url::Url;

use crate::auth::GoogleAuth;
use crate::mapping::{self, google_calendar_id};
use crate::{api, oauth};

/// Historique récupéré lors d'une synchronisation complète.
const HISTORY: SignedDuration = SignedDuration::from_hours(24 * 400);

#[derive(Debug, Clone)]
pub struct GoogleProvider {
    auth: Arc<GoogleAuth>,
}

fn other(e: impl std::fmt::Display) -> ProviderError {
    ProviderError::Other(e.to_string())
}

fn network(e: &reqwest::Error) -> ProviderError {
    ProviderError::Network(e.to_string())
}

#[derive(Deserialize)]
struct ApiErrorBody {
    error: ApiError,
}

#[derive(Deserialize)]
struct ApiError {
    #[serde(default)]
    message: String,
    #[serde(default)]
    errors: Vec<ApiErrorItem>,
}

#[derive(Deserialize)]
struct ApiErrorItem {
    #[serde(default)]
    reason: String,
}

async fn error_from(response: Response) -> ProviderError {
    let status = response.status();
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<i64>().ok())
        .map(SignedDuration::from_secs);
    let (message, reason) = match response.json::<ApiErrorBody>().await {
        Ok(body) => (
            body.error.message,
            body.error
                .errors
                .into_iter()
                .next()
                .map_or_else(String::new, |e| e.reason),
        ),
        Err(_) => (String::new(), String::new()),
    };
    match status {
        StatusCode::UNAUTHORIZED => ProviderError::Unauthorized,
        StatusCode::GONE => ProviderError::CursorExpired,
        StatusCode::PRECONDITION_FAILED => ProviderError::Conflict,
        StatusCode::TOO_MANY_REQUESTS => ProviderError::RateLimited { retry_after },
        StatusCode::FORBIDDEN
            if matches!(
                reason.as_str(),
                "rateLimitExceeded" | "userRateLimitExceeded"
            ) =>
        {
            ProviderError::RateLimited { retry_after }
        }
        s if s.is_server_error() => ProviderError::Network(format!("Google a répondu {s}")),
        s => ProviderError::Other(format!("Google a répondu {s} : {message}")),
    }
}

impl GoogleProvider {
    pub fn new(auth: Arc<GoogleAuth>) -> Self {
        Self { auth }
    }

    pub fn auth(&self) -> &Arc<GoogleAuth> {
        &self.auth
    }

    fn url(&self, segments: &[&str]) -> Result<Url, ProviderError> {
        let mut url = Url::parse(&self.auth.endpoints().api).map_err(other)?;
        url.path_segments_mut()
            .map_err(|()| other("URL d'API invalide"))?
            .pop_if_empty()
            .extend(segments);
        Ok(url)
    }

    /// Envoie la requête avec un jeton d'accès ; après un 401, renouvelle le
    /// jeton et réessaie une fois.
    async fn send(
        &self,
        account: &Account,
        build: impl Fn(&reqwest::Client) -> RequestBuilder + Send + Sync,
    ) -> Result<Response, ProviderError> {
        for attempt in 0..2 {
            let token = self.auth.access_token(&account.id).await?;
            let response = build(self.auth.http())
                .bearer_auth(token)
                .send()
                .await
                .map_err(|e| network(&e))?;
            if response.status().is_success() {
                return Ok(response);
            }
            if response.status() == StatusCode::UNAUTHORIZED && attempt == 0 {
                self.auth.invalidate(&account.id);
                continue;
            }
            return Err(error_from(response).await);
        }
        Err(ProviderError::Unauthorized)
    }

    async fn json<T: serde::de::DeserializeOwned>(response: Response) -> Result<T, ProviderError> {
        response.json().await.map_err(|e| network(&e))
    }
}

#[async_trait]
impl CalendarProvider for GoogleProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Google
    }

    async fn list_calendars(&self, account: &Account) -> Result<Vec<Calendar>, ProviderError> {
        let mut calendars = Vec::new();
        let mut page: Option<String> = None;
        loop {
            let mut url = self.url(&["users", "me", "calendarList"])?;
            url.query_pairs_mut().append_pair("maxResults", "250");
            if let Some(token) = &page {
                url.query_pairs_mut().append_pair("pageToken", token);
            }
            let response = self.send(account, |http| http.get(url.clone())).await?;
            let list: api::CalendarList = Self::json(response).await?;
            calendars.extend(
                list.items
                    .iter()
                    .map(|entry| mapping::calendar(&account.id, entry)),
            );
            match list.next_page_token {
                Some(token) => page = Some(token),
                None => return Ok(calendars),
            }
        }
    }

    async fn sync_events(
        &self,
        account: &Account,
        calendar: &CalendarId,
        cursor: Option<&SyncCursor>,
    ) -> Result<SyncBatch, ProviderError> {
        let google_id = google_calendar_id(calendar);
        let time_min = Timestamp::now()
            .checked_sub(HISTORY)
            .map_err(other)?
            .to_string();
        let mut changes = Vec::new();
        let mut page: Option<String> = None;
        loop {
            let mut url = self.url(&["calendars", google_id, "events"])?;
            {
                let mut query = url.query_pairs_mut();
                // Occurrences des répétitions dépliées par Google.
                query
                    .append_pair("maxResults", "2500")
                    .append_pair("singleEvents", "true");
                match cursor {
                    Some(c) => query.append_pair("syncToken", &c.0),
                    None => query.append_pair("timeMin", &time_min),
                };
                if let Some(token) = &page {
                    query.append_pair("pageToken", token);
                }
            }
            let response = self.send(account, |http| http.get(url.clone())).await?;
            let events: api::Events = Self::json(response).await?;
            for raw in &events.items {
                if raw.status.as_deref() == Some("cancelled") {
                    changes.push(EventChange::Removed(EventId::new(raw.id.clone())));
                    continue;
                }
                match mapping::event(calendar, raw) {
                    Ok(event) => changes.push(EventChange::Upsert(event)),
                    Err(err) => log::warn!("événement ignoré dans {calendar} : {err}"),
                }
            }
            if let Some(token) = events.next_page_token {
                page = Some(token);
                continue;
            }
            if events.next_sync_token.is_none() {
                log::warn!("pas de syncToken pour {calendar} : prochaine sync complète");
            }
            return Ok(SyncBatch {
                changes,
                next_cursor: events.next_sync_token.map(SyncCursor),
                full_resync: cursor.is_none(),
            });
        }
    }

    async fn create_event(
        &self,
        account: &Account,
        draft: &EventDraft,
    ) -> Result<Event, ProviderError> {
        let mut url = self.url(&[
            "calendars",
            google_calendar_id(&draft.calendar_id),
            "events",
        ])?;
        url.query_pairs_mut()
            .append_pair("conferenceDataVersion", "1");
        let body = mapping::new_event(draft, &oauth::random_token(16)?);
        let response = self
            .send(account, |http| http.post(url.clone()).json(&body))
            .await?;
        let raw: api::Event = Self::json(response).await?;
        mapping::event(&draft.calendar_id, &raw).map_err(other)
    }

    async fn update_event(&self, account: &Account, event: &Event) -> Result<Event, ProviderError> {
        let url = self.url(&[
            "calendars",
            google_calendar_id(&event.calendar_id),
            "events",
            event.id.as_str(),
        ])?;
        let body = mapping::event_patch(event);
        let etag = event.etag.clone();
        let response = self
            .send(account, |http| {
                let request = http.patch(url.clone()).json(&body);
                match &etag {
                    Some(tag) => request.header(reqwest::header::IF_MATCH, tag),
                    None => request,
                }
            })
            .await?;
        let raw: api::Event = Self::json(response).await?;
        mapping::event(&event.calendar_id, &raw).map_err(other)
    }

    async fn delete_event(
        &self,
        account: &Account,
        calendar: &CalendarId,
        event: &EventId,
        etag: Option<&str>,
    ) -> Result<(), ProviderError> {
        let url = self.url(&[
            "calendars",
            google_calendar_id(calendar),
            "events",
            event.as_str(),
        ])?;
        let result = self
            .send(account, |http| {
                let request = http.delete(url.clone());
                match etag {
                    Some(tag) => request.header(reqwest::header::IF_MATCH, tag),
                    None => request,
                }
            })
            .await;
        match result {
            // 410 : déjà supprimé, le résultat voulu est atteint.
            Ok(_) | Err(ProviderError::CursorExpired) => Ok(()),
            Err(err) => Err(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use rdv_core::model::{EventTime, ReminderPolicy};
    use rdv_core::ports::SecretStore;
    use rdv_core::{AccountId, EventStatus};
    use serde_json::json;
    use wiremock::matchers::{body_partial_json, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::auth::tests::{MemorySecrets, auth_for, mock_refresh};

    fn account() -> Account {
        Account {
            id: AccountId::new("moi@example.com"),
            provider: ProviderKind::Google,
            email: "moi@example.com".into(),
            label: "Perso".into(),
        }
    }

    async fn google(server: &MockServer) -> GoogleProvider {
        mock_refresh(server, "at").await;
        let secrets = Arc::new(MemorySecrets::default());
        secrets
            .set(&GoogleAuth::secret_key(&account().id), "rt")
            .unwrap();
        GoogleProvider::new(Arc::new(auth_for(server, secrets)))
    }

    fn cal() -> CalendarId {
        mapping::calendar_key(&account().id, "famille@group.calendar.google.com")
    }

    const EVENTS_PATH: &str = "/calendar/v3/calendars/famille@group.calendar.google.com/events";

    #[tokio::test]
    async fn lists_calendars_across_pages() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/calendar/v3/users/me/calendarList"))
            .and(query_param("pageToken", "p2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{"id": "famille@group.calendar.google.com", "summary": "Famille", "accessRole": "writer", "selected": true}]
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/calendar/v3/users/me/calendarList"))
            .and(header("authorization", "Bearer at"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{"id": "moi@example.com", "summary": "moi@example.com", "primary": true, "accessRole": "owner", "selected": true}],
                "nextPageToken": "p2"
            })))
            .mount(&server)
            .await;
        let calendars = google(&server)
            .await
            .list_calendars(&account())
            .await
            .unwrap();
        let names: Vec<_> = calendars.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["moi@example.com", "Famille"]);
        assert!(calendars[0].primary);
        assert_eq!(calendars[1].id, cal());
    }

    #[tokio::test]
    async fn full_sync_pages_and_returns_cursor() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(EVENTS_PATH))
            .and(query_param("pageToken", "p2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [
                    {"id": "b", "status": "confirmed", "summary": "Yoga",
                     "start": {"date": "2026-12-16"}, "end": {"date": "2026-12-17"}},
                    {"id": "cassé", "status": "confirmed"}
                ],
                "nextSyncToken": "sync-1"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(EVENTS_PATH))
            .and(query_param("singleEvents", "true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{"id": "a", "status": "confirmed", "summary": "Dentiste",
                    "start": {"dateTime": "2026-12-15T17:30:00+01:00"},
                    "end": {"dateTime": "2026-12-15T18:00:00+01:00"}}],
                "nextPageToken": "p2"
            })))
            .mount(&server)
            .await;

        let batch = google(&server)
            .await
            .sync_events(&account(), &cal(), None)
            .await
            .unwrap();
        assert!(batch.full_resync);
        assert_eq!(batch.next_cursor, Some(SyncCursor("sync-1".into())));
        let titles: Vec<_> = batch
            .changes
            .iter()
            .filter_map(|c| match c {
                EventChange::Upsert(e) => Some(e.title.as_str()),
                EventChange::Removed(_) => None,
            })
            .collect();
        assert_eq!(
            titles,
            ["Dentiste", "Yoga"],
            "l'événement sans date est ignoré"
        );
    }

    #[tokio::test]
    async fn incremental_sync_maps_removals_and_expired_cursor() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(EVENTS_PATH))
            .and(query_param("syncToken", "périmé"))
            .respond_with(ResponseTemplate::new(410).set_body_json(json!({
                "error": {"code": 410, "message": "Sync token is no longer valid", "errors": [{"reason": "fullSyncRequired"}]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(EVENTS_PATH))
            .and(query_param("syncToken", "sync-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{"id": "a", "status": "cancelled"}],
                "nextSyncToken": "sync-2"
            })))
            .mount(&server)
            .await;
        let provider = google(&server).await;

        let batch = provider
            .sync_events(&account(), &cal(), Some(&SyncCursor("sync-1".into())))
            .await
            .unwrap();
        assert!(!batch.full_resync);
        assert_eq!(batch.changes, [EventChange::Removed(EventId::new("a"))]);

        let expired = provider
            .sync_events(&account(), &cal(), Some(&SyncCursor("périmé".into())))
            .await;
        assert!(matches!(expired, Err(ProviderError::CursorExpired)));
    }

    #[tokio::test]
    async fn retries_once_after_401_then_maps_errors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/calendar/v3/users/me/calendarList"))
            .respond_with(ResponseTemplate::new(401))
            .expect(2)
            .mount(&server)
            .await;
        let provider = google(&server).await;
        assert!(matches!(
            provider.list_calendars(&account()).await,
            Err(ProviderError::Unauthorized)
        ));

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(EVENTS_PATH))
            .respond_with(ResponseTemplate::new(403).set_body_json(json!({
                "error": {"code": 403, "message": "Rate Limit Exceeded", "errors": [{"reason": "rateLimitExceeded"}]}
            })))
            .mount(&server)
            .await;
        let provider = google(&server).await;
        assert!(matches!(
            provider.sync_events(&account(), &cal(), None).await,
            Err(ProviderError::RateLimited { .. })
        ));
    }

    #[tokio::test]
    async fn writes_events_with_meet_and_etag() {
        let server = MockServer::start().await;
        let created = json!({"id": "n", "etag": "\"2\"", "status": "confirmed", "summary": "Point",
            "start": {"dateTime": "2026-12-15T09:00:00Z"}, "end": {"dateTime": "2026-12-15T09:30:00Z"},
            "hangoutLink": "https://meet.google.com/abc-defg-hij"});
        Mock::given(method("POST"))
            .and(path(EVENTS_PATH))
            .and(query_param("conferenceDataVersion", "1"))
            .and(body_partial_json(json!({"conferenceData": {"createRequest": {"conferenceSolutionKey": {"type": "hangoutsMeet"}}}})))
            .respond_with(ResponseTemplate::new(200).set_body_json(created.clone()))
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path(format!("{EVENTS_PATH}/n")))
            .and(header("if-match", "\"2\""))
            .respond_with(ResponseTemplate::new(412))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("{EVENTS_PATH}/n")))
            .respond_with(ResponseTemplate::new(410))
            .mount(&server)
            .await;
        let provider = google(&server).await;
        let at = |s: &str| EventTime::At {
            instant: s.parse().unwrap(),
            tz: None,
        };
        let draft = EventDraft {
            calendar_id: cal(),
            title: "Point".into(),
            description: None,
            location: None,
            start: at("2026-12-15T09:00:00Z"),
            end: at("2026-12-15T09:30:00Z"),
            add_video_conference: true,
            reminders: ReminderPolicy::calendar_default(),
        };

        let event = provider.create_event(&account(), &draft).await.unwrap();
        assert_eq!(event.status, EventStatus::Confirmed);
        assert!(event.conference.is_some());

        assert!(matches!(
            provider.update_event(&account(), &event).await,
            Err(ProviderError::Conflict)
        ));
        provider
            .delete_event(&account(), &cal(), &event.id, event.etag.as_deref())
            .await
            .unwrap();
    }
}

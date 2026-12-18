use serde::{Deserialize, Serialize};
use serde_json::Value;

const BASE_URL: &str = "https://jmail.world";
const ACTION_SEARCH_FLIGHTS: &str = "4009a576c4a50591b90914117c9998a17456508206";
const ACTION_TOP_PASSENGERS: &str = "404c1e0d0911e748a8cfd2b1b4487f520081c96a14";
const ACTION_SEARCH_ORDERS: &str = "4052405761f9ae737eba0cdfa7be3cbb3ae8ee64d8";

pub struct Client {
    http: reqwest::Client,
}

// --- Email types ---

#[derive(Debug, Deserialize)]
pub struct SearchResult {
    pub results: Vec<SearchHit>,
    pub total: u32,
    pub page: u32,
    #[serde(rename = "totalPages")]
    pub total_pages: u32,
}

#[derive(Debug, Deserialize)]
pub struct SearchHit {
    pub thread: ThreadSummary,
    #[serde(rename = "matchedEmail")]
    pub matched_email: Option<MatchedEmail>,
}

#[derive(Debug, Deserialize)]
pub struct ThreadSummary {
    pub doc_id: Option<String>,
    pub subject: Option<String>,
    pub latest_sender_name: Option<String>,
    pub formatted_date: Option<String>,
    pub preview: Option<String>,
    pub count: Option<u32>,
    pub attachments: Option<u32>,
    #[serde(rename = "starCount")]
    pub star_count: Option<u32>,
    #[serde(rename = "isRedacted")]
    pub is_redacted: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct MatchedEmail {
    pub content_markdown: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ThreadResponse {
    pub thread: ThreadDetail,
    #[serde(rename = "hasRedactions")]
    pub has_redactions: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ThreadDetail {
    pub subject: Option<String>,
    pub messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub id: String,
    pub sender_name: Option<String>,
    pub to_recipients: Option<Vec<String>>,
    pub cc_recipients: Option<Vec<String>>,
    pub content_markdown: Option<String>,
    pub attachments: Option<u32>,
    pub formatted_date: Option<String>,
    pub formatted_time: Option<String>,
    pub is_from_epstein: Option<bool>,
    #[serde(rename = "isRedacted")]
    pub is_redacted: Option<bool>,
}

// --- People types ---

#[derive(Debug, Deserialize)]
pub struct PeopleResult {
    pub contacts: Vec<Contact>,
}

#[derive(Debug, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub email_count: u32,
}

// --- Stats ---

#[derive(Debug, Deserialize)]
pub struct Stats {
    pub inbox: u32,
    pub sent: u32,
    pub starred: u32,
    pub unredactions: u32,
}

// --- Photos types ---

#[derive(Debug, Deserialize)]
pub struct PhotosListResponse {
    pub photos: Vec<Photo>,
}

#[derive(Debug, Deserialize)]
pub struct Photo {
    pub id: String,
    pub source: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct PhotosSearchResponse {
    pub photos: Vec<PhotoSearchHit>,
}

#[derive(Debug, Deserialize)]
pub struct PhotoSearchHit {
    pub id: String,
    pub description: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    #[serde(rename = "personNames")]
    pub person_names: Option<Vec<String>>,
}

// --- Documents types ---

#[derive(Debug, Deserialize)]
pub struct DocumentsInitialResponse {
    pub documents: Vec<Document>,
    #[serde(rename = "totalCount")]
    pub total_count: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct Document {
    pub id: String,
    pub original_filename: Option<String>,
    pub page_count: Option<u32>,
    pub size: Option<u64>,
    pub redacted: Option<bool>,
    pub ui_document_folder_path: Option<String>,
    pub tags: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentSearchResponse {
    pub results: Vec<Document>,
    #[serde(rename = "hasMore")]
    pub has_more: Option<bool>,
}

// --- Semantic search types ---

#[derive(Debug, Deserialize)]
pub struct SemanticSearchResponse {
    pub results: Vec<SemanticHit>,
}

#[derive(Debug, Deserialize)]
pub struct SemanticHit {
    pub id: String,
    pub source: Option<String>,
    pub doc_id: Option<String>,
    pub doc_title: Option<String>,
    pub doc_description: Option<String>,
    pub doc_severity_score: Option<u32>,
    pub doc_document_type: Option<String>,
    pub doc_investigative_relevance: Option<String>,
}

// --- Taxonomy types ---

#[derive(Debug, Deserialize)]
pub struct TaxonomyResponse {
    pub categories: Vec<TopicCategory>,
    #[serde(rename = "totalThreads")]
    pub total_threads: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct TopicCategory {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub thread_count: Option<u64>,
    #[serde(default)]
    pub children: Vec<TopicSubcategory>,
}

#[derive(Debug, Deserialize)]
pub struct TopicSubcategory {
    pub id: String,
    pub name: String,
    pub thread_count: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct TopicThreadsResponse {
    pub threads: Vec<TopicThread>,
    #[serde(rename = "hasMore", default)]
    pub has_more: bool,
    #[serde(rename = "coOccurrence", default)]
    pub co_occurrence: Vec<CoOccurrence>,
}

#[derive(Debug, Deserialize)]
pub struct TopicThread {
    pub doc_id: String,
    pub subject: Option<String>,
    pub sender: Option<String>,
    pub preview: Option<String>,
    pub date: Option<String>,
    pub message_count: Option<u32>,
    #[serde(rename = "email_drop_id")]
    pub email_drop_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CoOccurrence {
    pub topic_id: String,
    pub co_count: u64,
}

// --- Attachment types ---

#[derive(Debug, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub filename: String,
    pub content_type: Option<String>,
    pub size: Option<u64>,
    pub sender_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AttachmentsResponse {
    attachments: Vec<Attachment>,
}

// --- Request bodies ---

#[derive(Debug, Serialize)]
struct DocSearchBody {
    query: String,
    limit: u32,
    cursor: Option<String>,
}

#[derive(Debug, Serialize)]
struct SemanticSearchBody {
    query: String,
    limit: u32,
}

// --- Flight types (Server Action) ---

#[derive(Debug, Deserialize)]
pub struct Flight {
    pub id: String,
    pub aircraft: FlightAircraft,
    pub departure: FlightEndpoint,
    pub arrival: FlightEndpoint,
    pub duration_minutes: Option<u32>,
    pub crew: Vec<FlightPerson>,
    pub passengers: Vec<FlightPerson>,
    pub notable: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct FlightAircraft {
    pub registration: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FlightEndpoint {
    pub airport_code: Option<String>,
    pub city: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FlightPerson {
    pub name: String,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TopPassenger {
    pub name: String,
    #[serde(rename = "flightCount")]
    pub flight_count: u32,
}

// --- Jamazon types (Server Action) ---

#[derive(Debug, Deserialize)]
pub struct AmazonOrder {
    pub id: String,
    pub status: Option<String>,
    pub product_name: Option<String>,
    pub price: Option<f64>,
    pub order_date: Option<String>,
    pub delivery_date: Option<String>,
    pub product_title: Option<String>,
    pub product_price: Option<f64>,
    pub product_asin: Option<String>,
}

// --- JMessage types (RSC + iMessage API) ---

#[derive(Debug, Deserialize)]
pub struct Conversation {
    pub name: String,
    pub slug: String,
    #[serde(rename = "lastMessage")]
    pub last_message: Option<String>,
    pub time: Option<String>,
    #[serde(rename = "messageCount")]
    pub message_count: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct IMessage {
    pub text: Option<String>,
    pub sender: Option<String>,
    pub time: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImessageSearchResponse {
    pub messages: Vec<ImessageSearchHit>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImessageSearchHit {
    pub conversation_name: String,
    pub conversation_slug: String,
    pub message_text: Option<String>,
    pub message_sender: Option<String>,
    pub message_time: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StarredMessagesResponse {
    pub messages: Vec<StarredMessage>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarredMessage {
    pub conversation_name: String,
    pub conversation_slug: String,
    pub text: Option<String>,
    pub sender: Option<String>,
    pub time: Option<String>,
    pub star_count: Option<u64>,
}

impl Client {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent("jmail-cli/0.1")
            .build()
            .expect("failed to create HTTP client");
        Self { http }
    }

    async fn get_json<T: serde::de::DeserializeOwned>(
        req: reqwest::RequestBuilder,
    ) -> Result<T, String> {
        let resp = req.send().await.map_err(|e| e.to_string())?;
        resp.error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())
    }

    async fn send_text(req: reqwest::RequestBuilder) -> Result<String, String> {
        let resp = req.send().await.map_err(|e| e.to_string())?;
        resp.error_for_status()
            .map_err(|e| e.to_string())?
            .text()
            .await
            .map_err(|e| e.to_string())
    }

    // --- Email endpoints ---

    pub async fn search_emails(
        &self,
        query: &str,
        page: u32,
        limit: u32,
        source: Option<&str>,
        after: Option<&str>,
        before: Option<&str>,
    ) -> Result<SearchResult, String> {
        let url = format!("{BASE_URL}/api/emails/search");
        let mut params = vec![
            ("q", query.to_string()),
            ("page", page.to_string()),
            ("limit", limit.to_string()),
        ];
        if let Some(source) = source {
            params.push(("source", source.to_string()));
        }
        if let Some(after) = after {
            params.push(("after", after.to_string()));
        }
        if let Some(before) = before {
            params.push(("before", before.to_string()));
        }
        Self::get_json(self.http.get(url).query(&params)).await
    }

    pub async fn get_thread(&self, doc_id: &str) -> Result<ThreadResponse, String> {
        let url = format!("{BASE_URL}/api/threads/{doc_id}");
        Self::get_json(self.http.get(url)).await
    }

    pub async fn search_people(&self, query: &str) -> Result<PeopleResult, String> {
        let url = format!("{BASE_URL}/api/people/top-email-contacts");
        Self::get_json(self.http.get(url).query(&[("q", query)])).await
    }

    pub async fn get_stats(&self) -> Result<Stats, String> {
        let url = format!("{BASE_URL}/api/thread-counts");
        Self::get_json(self.http.get(url).query(&[("source", "inbox")])).await
    }

    // --- Photo endpoints ---

    pub async fn list_photos(&self) -> Result<PhotosListResponse, String> {
        let url = format!("{BASE_URL}/api/photos");
        Self::get_json(self.http.get(url).query(&[("newOnly", "false")])).await
    }

    pub async fn search_photos(&self, query: &str) -> Result<PhotosSearchResponse, String> {
        let url = format!("{BASE_URL}/api/photos/search");
        Self::get_json(self.http.get(url).query(&[("q", query)])).await
    }

    // --- Document endpoints ---

    pub async fn list_documents(&self) -> Result<DocumentsInitialResponse, String> {
        let url = format!("{BASE_URL}/api/documents/initial");
        Self::get_json(self.http.get(url)).await
    }

    pub async fn list_new_documents(&self) -> Result<DocumentsInitialResponse, String> {
        let url = format!("{BASE_URL}/api/documents/initial/new-only");
        Self::get_json(self.http.get(url)).await
    }

    pub async fn search_documents(
        &self,
        query: &str,
        limit: u32,
        cursor: Option<&str>,
    ) -> Result<DocumentSearchResponse, String> {
        let url = format!("{BASE_URL}/api/documents/search");
        let body = DocSearchBody {
            query: query.to_string(),
            limit,
            cursor: cursor.map(|s| s.to_string()),
        };
        Self::get_json(self.http.post(url).json(&body)).await
    }

    // --- Taxonomy endpoints ---

    pub async fn get_topics(&self) -> Result<TaxonomyResponse, String> {
        let url = format!("{BASE_URL}/api/taxonomy");
        Self::get_json(self.http.get(url)).await
    }

    pub async fn get_topic_threads(
        &self,
        topic_id: &str,
        page: u32,
    ) -> Result<TopicThreadsResponse, String> {
        let url = format!("{BASE_URL}/api/taxonomy/threads/{topic_id}/page/{page}");
        Self::get_json(self.http.get(url)).await
    }

    // --- Attachment endpoints ---

    pub async fn get_attachments(&self, email_id: &str) -> Result<Vec<Attachment>, String> {
        let url = format!("{BASE_URL}/api/attachments/list");
        let resp: AttachmentsResponse = Self::get_json(
            self.http
                .get(url)
                .query(&[("emailId", email_id.to_string())]),
        )
        .await?;
        Ok(resp.attachments)
    }

    pub async fn download_attachment(
        &self,
        attachment_id: &str,
    ) -> Result<(Vec<u8>, Option<String>), String> {
        let url = format!("{BASE_URL}/api/attachments/{attachment_id}");
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        let filename = resp
            .headers()
            .get(reqwest::header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split("filename=\"").nth(1))
            .and_then(|v| v.split('"').next())
            .map(str::to_string);
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        Ok((bytes.to_vec(), filename))
    }

    // --- Semantic search ---

    pub async fn semantic_search(
        &self,
        query: &str,
        limit: u32,
    ) -> Result<SemanticSearchResponse, String> {
        let url = format!("{BASE_URL}/api/turbopuffer-search");
        let body = SemanticSearchBody {
            query: query.to_string(),
            limit,
        };
        Self::get_json(self.http.post(url).json(&body)).await
    }

    // --- Photo image URL ---

    pub fn photo_url(&self, photo_id: &str) -> String {
        format!("https://assets.getkino.com/photos/{photo_id}")
    }

    pub async fn download_photo(&self, url: &str) -> Result<Vec<u8>, String> {
        let resp = self.http.get(url).send().await.map_err(|e| e.to_string())?;
        let bytes = resp
            .error_for_status()
            .map_err(|e| e.to_string())?
            .bytes()
            .await
            .map_err(|e| e.to_string())?;
        Ok(bytes.to_vec())
    }

    // --- Server Action helpers ---

    async fn call_server_action(
        &self,
        path: &str,
        action_id: &str,
        args: &Value,
    ) -> Result<String, String> {
        let url = format!("{BASE_URL}/{path}");
        Self::send_text(
            self.http
                .post(url)
                .header("Next-Action", action_id)
                .header("Accept", "text/x-component")
                .json(args),
        )
        .await
    }

    fn parse_rsc_line<T: serde::de::DeserializeOwned>(
        response: &str,
        line_key: &str,
    ) -> Result<T, String> {
        let prefix = format!("{line_key}:");
        for line in response.lines() {
            if line.starts_with(&prefix) {
                let data = line[prefix.len()..].replace("\"$undefined\"", "null");
                return serde_json::from_str(&data).map_err(|e| format!("JSON parse error: {e}"));
            }
        }
        Err(format!("RSC line '{line_key}' not found"))
    }

    fn parse_rsc_array<T: serde::de::DeserializeOwned>(
        response: &str,
        key: &str,
    ) -> Result<Vec<T>, String> {
        let prefix = format!("\"{key}\":");
        let marker = format!("{prefix}[{{\"id\":");
        let idx = response
            .find(&marker)
            .ok_or_else(|| format!("{key} not found"))?;
        let start = idx + prefix.len();

        let bytes = response.as_bytes();
        let mut depth = 0i32;
        let mut end = start;
        let mut in_string = false;
        let mut escape = false;
        for (i, &c) in bytes.iter().enumerate().skip(start) {
            if escape {
                escape = false;
                continue;
            }
            if c == b'\\' && in_string {
                escape = true;
                continue;
            }
            if c == b'"' {
                in_string = !in_string;
                continue;
            }
            if in_string {
                continue;
            }
            if c == b'[' {
                depth += 1;
            } else if c == b']' {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
        }

        let data = response[start..end].replace("\"$undefined\"", "null");
        serde_json::from_str(&data).map_err(|e| format!("JSON parse: {e}"))
    }

    // --- Flight endpoints (Server Actions) ---

    pub async fn search_flights(
        &self,
        query: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Flight>, String> {
        let args = serde_json::json!([{
            "query": query,
            "limit": limit,
            "offset": offset
        }]);
        let resp = self
            .call_server_action("jflights", ACTION_SEARCH_FLIGHTS, &args)
            .await?;
        Self::parse_rsc_line(&resp, "1")
    }

    pub async fn get_top_passengers(&self) -> Result<Vec<TopPassenger>, String> {
        let args = serde_json::json!([]);
        let resp = self
            .call_server_action("jflights", ACTION_TOP_PASSENGERS, &args)
            .await?;
        Self::parse_rsc_line(&resp, "1")
    }

    // --- Jamazon endpoints (Server Actions) ---

    pub async fn search_orders(&self, query: &str, limit: u32) -> Result<Vec<AmazonOrder>, String> {
        let args = serde_json::json!([{
            "query": query,
            "limit": limit
        }]);
        let resp = self
            .call_server_action("jamazon", ACTION_SEARCH_ORDERS, &args)
            .await?;
        Self::parse_rsc_line(&resp, "1")
    }

    // --- JMessage endpoints (RSC) ---

    pub async fn get_conversations(&self) -> Result<Vec<Conversation>, String> {
        let resp = Self::send_text(
            self.http
                .get(format!("{BASE_URL}/messages"))
                .header("RSC", "1")
                .header("Accept", "text/x-component"),
        )
        .await?;
        Self::parse_rsc_array(&resp, "conversations")
    }

    pub async fn get_messages(&self, slug: &str) -> Result<Vec<IMessage>, String> {
        let resp = Self::send_text(
            self.http
                .get(format!("{BASE_URL}/messages/{slug}"))
                .header("RSC", "1")
                .header("Accept", "text/x-component"),
        )
        .await?;
        Self::parse_rsc_array(&resp, "messages")
    }

    pub async fn search_imessages(&self, query: &str) -> Result<ImessageSearchResponse, String> {
        let url = format!("{BASE_URL}/api/imessage/search");
        Self::get_json(self.http.get(url).query(&[("q", query)])).await
    }

    pub async fn get_starred_imessages(&self) -> Result<StarredMessagesResponse, String> {
        let url = format!("{BASE_URL}/api/imessage/starred");
        Self::get_json(self.http.get(url)).await
    }
}

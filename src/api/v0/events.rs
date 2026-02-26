use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    db::models::{
        event::{CreateEvent, Event},
        group::{CreateGroup, Group, GroupHash},
        organization::Organization,
        project::Project,
    },
    error::{AppError, Result},
    utils::hashing::calculate_event_hash,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    100
}

#[derive(Debug, Serialize)]
pub struct EventResponse {
    pub id: String,
    pub event_id: String,
    pub project_id: i64,
    pub group_id: Option<i64>,
    pub timestamp: String,
    pub data: Value,
}

#[derive(Debug, Serialize)]
pub struct EventListResponse {
    pub data: Vec<EventResponse>,
}

impl From<Event> for EventResponse {
    fn from(e: Event) -> Self {
        Self {
            id: e.id.to_string(),
            event_id: e.event_id.to_string(),
            project_id: e.project_id,
            group_id: e.group_id,
            timestamp: e.timestamp.to_rfc3339(),
            data: e.event_data,
        }
    }
}

pub async fn list_by_project(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, project_slug)): Path<(String, String)>,
    Query(query): Query<ListQuery>,
) -> Result<Json<EventListResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let project = Project::find_by_org_and_slug(&state.db_pool, org.id, &project_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Project '{}' not found",
            project_slug
        )))?;

    let events =
        Event::list_by_project(&state.db_pool, project.id, query.limit, query.offset).await?;

    let data: Vec<EventResponse> = events.into_iter().map(Into::into).collect();

    Ok(Json(EventListResponse { data }))
}

pub async fn list_by_issue(
    State(state): State<Arc<AppState>>,
    Path(issue_id): Path<i64>,
    Query(query): Query<ListQuery>,
) -> Result<Json<EventListResponse>> {
    let events =
        Event::list_by_group(&state.db_pool, issue_id, query.limit, query.offset).await?;

    let data: Vec<EventResponse> = events.into_iter().map(Into::into).collect();

    Ok(Json(EventListResponse { data }))
}

pub async fn details(
    State(state): State<Arc<AppState>>,
    Path(event_id): Path<String>,
) -> Result<Json<EventResponse>> {
    // Try to parse as UUID first
    let uuid = Uuid::parse_str(&event_id)
        .map_err(|_| AppError::BadRequest("Invalid event ID format".to_string()))?;

    // Find by event_id (this is a simplification - in production, we'd need project context)
    let event = sqlx::query_as::<_, Event>(
        r#"
        SELECT id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
        FROM events
        WHERE event_id = $1
        LIMIT 1
        "#,
    )
    .bind(uuid)
    .fetch_optional(&state.db_pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Event {} not found", event_id)))?;

    Ok(Json(event.into()))
}

// Event ingestion endpoint (SDK store endpoint)
pub async fn store(
    State(state): State<Arc<AppState>>,
    Path(project_id): Path<i64>,
    body: Bytes,
) -> Result<StatusCode> {
    // Parse event data
    let event_data: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("Invalid JSON: {}", e)))?;

    // Verify project exists
    let _project = Project::find_by_id(&state.db_pool, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Project {} not found", project_id)))?;

    // Get or extract event_id
    let event_id = event_data
        .get("event_id")
        .and_then(|v| v.as_str())
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| AppError::BadRequest("Invalid event_id format".to_string()))?
        .unwrap_or_else(Uuid::new_v4);

    // Calculate grouping hash
    let hash = calculate_event_hash(&event_data);

    // Find or create group
    let group = if let Some(group_hash) =
        GroupHash::find_by_hash(&state.db_pool, project_id, &hash).await?
    {
        // Update existing group
        Group::increment_times_seen(&state.db_pool, group_hash.group_id).await?;
        Group::find_by_id(&state.db_pool, group_hash.group_id).await?
    } else {
        // Create new group
        let title = event_data
            .get("title")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "<unknown>".to_string());

        let culprit = event_data
            .get("culprit")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let level = event_data
            .get("level")
            .and_then(|v| v.as_str())
            .map(|s| match s {
                "debug" => 10,
                "info" => 20,
                "warning" => 30,
                "error" => 40,
                "fatal" => 50,
                _ => 40,
            })
            .unwrap_or(40);

        let group_id = crate::utils::snowflake::generate_snowflake_id();

        let group =
            Group::create(&state.db_pool, group_id, project_id, &CreateGroup { title, culprit, level })
                .await?;

        // Create group hash
        GroupHash::create(&state.db_pool, project_id, group.id, &hash).await?;

        Some(group)
    };

    // Store the event
    Event::create(
        &state.db_pool,
        &CreateEvent {
            project_id,
            group_id: group.as_ref().map(|g| g.id),
            event_id,
            event_data,
        },
    )
    .await?;

    // Record first event for project if needed
    if group.is_some() {
        Project::record_first_event(&state.db_pool, project_id).await?;
    }

    Ok(StatusCode::CREATED)
}

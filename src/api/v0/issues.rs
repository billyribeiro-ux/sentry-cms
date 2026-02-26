use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    db::models::{
        group::{Group, UpdateGroup},
        organization::Organization,
        project::Project,
    },
    error::{AppError, Result},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
    pub status: Option<i32>,
}

fn default_limit() -> i64 {
    100
}

#[derive(Debug, Serialize)]
pub struct IssueResponse {
    pub id: String, // String for numeric ID to match Sentry API
    pub short_id: Option<String>,
    pub title: Option<String>,
    pub culprit: Option<String>,
    pub level: String,
    pub status: String,
    pub substatus: Option<String>,
    pub priority: Option<String>,
    pub times_seen: i32,
    pub first_seen: String,
    pub last_seen: String,
    pub resolved_at: Option<String>,
    pub project_id: i64,
}

#[derive(Debug, Serialize)]
pub struct IssueListResponse {
    pub data: Vec<IssueResponse>,
}

impl From<Group> for IssueResponse {
    fn from(g: Group) -> Self {
        Self {
            id: g.id.to_string(),
            short_id: g.short_id.map(|id| format!("{}-{}", id, id)), // Simplified short ID
            title: g.title,
            culprit: g.culprit,
            level: level_to_string(g.level),
            status: status_to_string(g.status),
            substatus: g.substatus.map(substatus_to_string),
            priority: g.priority.map(priority_to_string),
            times_seen: g.times_seen,
            first_seen: g.first_seen.to_rfc3339(),
            last_seen: g.last_seen.to_rfc3339(),
            resolved_at: g.resolved_at.map(|d| d.to_rfc3339()),
            project_id: g.project_id,
        }
    }
}

fn level_to_string(level: i32) -> String {
    match level {
        10 => "debug".to_string(),
        20 => "info".to_string(),
        30 => "warning".to_string(),
        40 => "error".to_string(),
        50 => "fatal".to_string(),
        _ => "error".to_string(),
    }
}

fn status_to_string(status: i32) -> String {
    match status {
        0 => "unresolved".to_string(),
        1 => "resolved".to_string(),
        2 => "ignored".to_string(),
        _ => "unresolved".to_string(),
    }
}

fn substatus_to_string(substatus: i32) -> String {
    match substatus {
        4 => "escalating".to_string(),
        5 => "ongoing".to_string(),
        6 => "regression".to_string(),
        7 => "new".to_string(),
        _ => "ongoing".to_string(),
    }
}

fn priority_to_string(priority: i32) -> String {
    match priority {
        25 => "low".to_string(),
        50 => "medium".to_string(),
        75 => "high".to_string(),
        _ => "medium".to_string(),
    }
}

pub async fn list_by_org(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Query(query): Query<ListQuery>,
) -> Result<Json<IssueListResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let issues =
        Group::list_by_organization(&state.db_pool, org.id, query.status, query.limit, query.offset)
            .await?;

    let data: Vec<IssueResponse> = issues.into_iter().map(Into::into).collect();

    Ok(Json(IssueListResponse { data }))
}

pub async fn list_by_project(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, project_slug)): Path<(String, String)>,
    Query(query): Query<ListQuery>,
) -> Result<Json<IssueListResponse>> {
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

    let issues =
        Group::list_by_project(&state.db_pool, project.id, query.status, query.limit, query.offset)
            .await?;

    let data: Vec<IssueResponse> = issues.into_iter().map(Into::into).collect();

    Ok(Json(IssueListResponse { data }))
}

pub async fn details(
    State(state): State<Arc<AppState>>,
    Path(issue_id): Path<i64>,
) -> Result<Json<IssueResponse>> {
    let issue = Group::find_by_id(&state.db_pool, issue_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Issue {} not found", issue_id)))?;

    Ok(Json(issue.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub status: Option<String>,
    pub priority: Option<String>,
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path(issue_id): Path<i64>,
    Json(req): Json<UpdateRequest>,
) -> Result<Json<IssueResponse>> {
    let issue = Group::find_by_id(&state.db_pool, issue_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Issue {} not found", issue_id)))?;

    let status = req.status.map(|s| match s.as_str() {
        "resolved" => 1,
        "unresolved" => 0,
        "ignored" => 2,
        _ => issue.status,
    });

    let priority = req.priority.map(|p| match p.as_str() {
        "low" => 25,
        "medium" => 50,
        "high" => 75,
        _ => issue.priority.unwrap_or(50),
    });

    let updated = Group::update(
        &state.db_pool,
        issue.id,
        &UpdateGroup {
            status,
            substatus: None,
            priority,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Issue not found".to_string()))?;

    Ok(Json(updated.into()))
}

#[derive(Debug, Deserialize)]
pub struct StatusUpdateRequest {
    pub status: String,
    pub substatus: Option<String>,
}

pub async fn update_status(
    State(state): State<Arc<AppState>>,
    Path(issue_id): Path<i64>,
    Json(req): Json<StatusUpdateRequest>,
) -> Result<Json<IssueResponse>> {
    let issue = Group::find_by_id(&state.db_pool, issue_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Issue {} not found", issue_id)))?;

    let status = match req.status.as_str() {
        "resolved" => 1,
        "unresolved" => 0,
        "ignored" => 2,
        _ => return Err(AppError::BadRequest(format!("Invalid status: {}", req.status))),
    };

    let substatus = req.substatus.map(|s| match s.as_str() {
        "escalating" => 4,
        "ongoing" => 5,
        "regression" => 6,
        "new" => 7,
        _ => 5,
    });

    let updated = Group::update(
        &state.db_pool,
        issue.id,
        &UpdateGroup {
            status: Some(status),
            substatus,
            priority: None,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Issue not found".to_string()))?;

    Ok(Json(updated.into()))
}

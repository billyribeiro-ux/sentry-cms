use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    db::models::{
        organization::Organization,
        project::{CreateProject, Project, UpdateProject},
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
}

fn default_limit() -> i64 {
    100
}

#[derive(Debug, Serialize)]
pub struct ProjectResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub platform: Option<String>,
    pub status: String,
    pub organization_id: i64,
    pub first_event: Option<String>,
    pub date_created: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectListResponse {
    pub data: Vec<ProjectResponse>,
}

impl From<Project> for ProjectResponse {
    fn from(p: Project) -> Self {
        Self {
            id: p.id,
            slug: p.slug.clone(),
            name: p.name,
            platform: p.platform,
            status: match p.status {
                0 => "active".to_string(),
                1 => "pending_deletion".to_string(),
                _ => "unknown".to_string(),
            },
            organization_id: p.organization_id,
            first_event: p.first_event_at.map(|d| d.to_rfc3339()),
            date_created: p.created_at.to_rfc3339(),
        }
    }
}

pub async fn list_by_org(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ProjectListResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let projects =
        Project::list_by_organization(&state.db_pool, org.id, query.limit, query.offset).await?;

    let data: Vec<ProjectResponse> = projects.into_iter().map(Into::into).collect();

    Ok(Json(ProjectListResponse { data }))
}

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub slug: String,
    pub name: String,
    pub platform: Option<String>,
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Json(req): Json<CreateRequest>,
) -> Result<(StatusCode, Json<ProjectResponse>)> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    // Check if slug already exists in org
    if Project::find_by_org_and_slug(&state.db_pool, org.id, &req.slug)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(format!(
            "Project with slug '{}' already exists in organization",
            req.slug
        )));
    }

    let project = Project::create(
        &state.db_pool,
        org.id,
        &CreateProject {
            slug: req.slug,
            name: req.name,
            platform: req.platform,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(project.into())))
}

pub async fn details(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, project_slug)): Path<(String, String)>,
) -> Result<Json<ProjectResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let project = Project::find_by_org_and_slug(&state.db_pool, org.id, &project_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Project '{}' not found in organization '{}'",
            project_slug, organization_slug
        )))?;

    Ok(Json(project.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub name: Option<String>,
    pub platform: Option<String>,
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, project_slug)): Path<(String, String)>,
    Json(req): Json<UpdateRequest>,
) -> Result<Json<ProjectResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let project = Project::find_by_org_and_slug(&state.db_pool, org.id, &project_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Project '{}' not found in organization '{}'",
            project_slug, organization_slug
        )))?;

    let updated = Project::update(
        &state.db_pool,
        project.id,
        &UpdateProject {
            name: req.name,
            platform: req.platform,
            status: None,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Project not found".to_string()))?;

    Ok(Json(updated.into()))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, project_slug)): Path<(String, String)>,
) -> Result<StatusCode> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let project = Project::find_by_org_and_slug(&state.db_pool, org.id, &project_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Project '{}' not found in organization '{}'",
            project_slug, organization_slug
        )))?;

    let deleted = Project::delete(&state.db_pool, project.id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Project not found".to_string()))
    }
}

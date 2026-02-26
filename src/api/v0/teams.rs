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
        team::{CreateTeam, Team, UpdateTeam},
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
pub struct TeamResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub organization_id: i64,
    pub date_created: String,
}

#[derive(Debug, Serialize)]
pub struct TeamListResponse {
    pub data: Vec<TeamResponse>,
}

impl From<Team> for TeamResponse {
    fn from(t: Team) -> Self {
        Self {
            id: t.id,
            slug: t.slug.clone(),
            name: t.name,
            status: match t.status {
                0 => "active".to_string(),
                1 => "pending_deletion".to_string(),
                _ => "unknown".to_string(),
            },
            organization_id: t.organization_id,
            date_created: t.created_at.to_rfc3339(),
        }
    }
}

pub async fn list_by_org(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Query(query): Query<ListQuery>,
) -> Result<Json<TeamListResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let teams =
        Team::list_by_organization(&state.db_pool, org.id, query.limit, query.offset).await?;

    let data: Vec<TeamResponse> = teams.into_iter().map(Into::into).collect();

    Ok(Json(TeamListResponse { data }))
}

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub slug: String,
    pub name: String,
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Json(req): Json<CreateRequest>,
) -> Result<(StatusCode, Json<TeamResponse>)> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    // Check if slug already exists in org
    if Team::find_by_org_and_slug(&state.db_pool, org.id, &req.slug)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(format!(
            "Team with slug '{}' already exists in organization",
            req.slug
        )));
    }

    let team = Team::create(
        &state.db_pool,
        org.id,
        &CreateTeam {
            slug: req.slug,
            name: req.name,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(team.into())))
}

pub async fn details(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, team_slug)): Path<(String, String)>,
) -> Result<Json<TeamResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let team = Team::find_by_org_and_slug(&state.db_pool, org.id, &team_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Team '{}' not found in organization '{}'",
            team_slug, organization_slug
        )))?;

    Ok(Json(team.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub name: Option<String>,
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, team_slug)): Path<(String, String)>,
    Json(req): Json<UpdateRequest>,
) -> Result<Json<TeamResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let team = Team::find_by_org_and_slug(&state.db_pool, org.id, &team_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Team '{}' not found in organization '{}'",
            team_slug, organization_slug
        )))?;

    let updated = Team::update(
        &state.db_pool,
        team.id,
        &UpdateTeam { name: req.name },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Team not found".to_string()))?;

    Ok(Json(updated.into()))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path((organization_slug, team_slug)): Path<(String, String)>,
) -> Result<StatusCode> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let team = Team::find_by_org_and_slug(&state.db_pool, org.id, &team_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Team '{}' not found in organization '{}'",
            team_slug, organization_slug
        )))?;

    let deleted = Team::delete(&state.db_pool, team.id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Team not found".to_string()))
    }
}

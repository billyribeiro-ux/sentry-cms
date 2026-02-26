use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    db::models::organization::{CreateOrganization, Organization, UpdateOrganization},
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
pub struct OrganizationResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub date_created: String,
}

#[derive(Debug, Serialize)]
pub struct OrganizationListResponse {
    pub data: Vec<OrganizationResponse>,
}

impl From<Organization> for OrganizationResponse {
    fn from(org: Organization) -> Self {
        Self {
            id: org.id,
            slug: org.slug,
            name: org.name,
            status: match org.status {
                0 => "active".to_string(),
                1 => "pending_deletion".to_string(),
                2 => "deletion_in_progress".to_string(),
                _ => "unknown".to_string(),
            },
            date_created: org.created_at.to_rfc3339(),
        }
    }
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> Result<Json<OrganizationListResponse>> {
    let organizations = Organization::list(&state.db_pool, query.limit, query.offset).await?;

    let data: Vec<OrganizationResponse> = organizations.into_iter().map(Into::into).collect();

    Ok(Json(OrganizationListResponse { data }))
}

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub slug: String,
    pub name: String,
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateRequest>,
) -> Result<(StatusCode, Json<OrganizationResponse>)> {
    // Check if slug already exists
    if Organization::find_by_slug(&state.db_pool, &req.slug)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(format!(
            "Organization with slug '{}' already exists",
            req.slug
        )));
    }

    let org = Organization::create(
        &state.db_pool,
        &CreateOrganization {
            slug: req.slug,
            name: req.name,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(org.into())))
}

pub async fn details(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
) -> Result<Json<OrganizationResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    Ok(Json(org.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub name: Option<String>,
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
    Json(req): Json<UpdateRequest>,
) -> Result<Json<OrganizationResponse>> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let updated = Organization::update(
        &state.db_pool,
        org.id,
        &UpdateOrganization {
            name: req.name,
            status: None,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Organization not found".to_string()))?;

    Ok(Json(updated.into()))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path(organization_slug): Path<String>,
) -> Result<StatusCode> {
    let org = Organization::find_by_slug(&state.db_pool, &organization_slug)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Organization '{}' not found",
            organization_slug
        )))?;

    let deleted = Organization::delete(&state.db_pool, org.id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Organization not found".to_string()))
    }
}

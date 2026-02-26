use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

use crate::AppState;

pub mod auth;
pub mod events;
pub mod health;
pub mod issues;
pub mod organizations;
pub mod projects;
pub mod teams;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        // Health check
        .route("/health", get(health::health_check))
        // Auth endpoints (no auth required)
        .route("/api/0/auth/", post(auth::login))
        // Organizations
        .route(
            "/api/0/organizations/",
            get(organizations::list).post(organizations::create),
        )
        .route(
            "/api/0/organizations/{organization_slug}/",
            get(organizations::details)
                .put(organizations::update)
                .delete(organizations::delete),
        )
        .route(
            "/api/0/organizations/{organization_slug}/projects/",
            get(projects::list_by_org).post(projects::create),
        )
        .route(
            "/api/0/organizations/{organization_slug}/teams/",
            get(teams::list_by_org).post(teams::create),
        )
        .route(
            "/api/0/organizations/{organization_slug}/issues/",
            get(issues::list_by_org),
        )
        // Projects
        .route(
            "/api/0/projects/{organization_slug}/{project_slug}/",
            get(projects::details)
                .put(projects::update)
                .delete(projects::delete),
        )
        .route(
            "/api/0/projects/{organization_slug}/{project_slug}/issues/",
            get(issues::list_by_project),
        )
        .route(
            "/api/0/projects/{organization_slug}/{project_slug}/events/",
            get(events::list_by_project),
        )
        // Issues (Groups)
        .route(
            "/api/0/issues/{issue_id}/",
            get(issues::details).put(issues::update),
        )
        .route(
            "/api/0/issues/{issue_id}/status/",
            put(issues::update_status),
        )
        .route(
            "/api/0/issues/{issue_id}/events/",
            get(events::list_by_issue),
        )
        // Events
        .route("/api/0/events/{event_id}/", get(events::details))
        // Event ingestion (store endpoint)
        .route(
            "/api/{project_id}/store/",
            post(events::store),
        )
        // Teams
        .route(
            "/api/0/teams/{organization_slug}/{team_slug}/",
            get(teams::details).put(teams::update).delete(teams::delete),
        )
}

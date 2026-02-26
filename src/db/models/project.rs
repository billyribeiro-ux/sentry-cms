use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub organization_id: i64,
    pub slug: String,
    pub name: String,
    pub platform: Option<String>,
    pub status: i32,
    pub flags: i64,
    pub first_event_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProject {
    pub slug: String,
    pub name: String,
    pub platform: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub platform: Option<String>,
    pub status: Option<i32>,
}

impl Project {
    pub async fn find_by_id(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<Option<Project>> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            SELECT id, organization_id, slug, name, platform, status, flags,
                   first_event_at, created_at, updated_at
            FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }

    pub async fn find_by_org_and_slug(
        pool: &sqlx::PgPool,
        organization_id: i64,
        slug: &str,
    ) -> anyhow::Result<Option<Project>> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            SELECT id, organization_id, slug, name, platform, status, flags,
                   first_event_at, created_at, updated_at
            FROM projects
            WHERE organization_id = $1 AND slug = $2
            "#,
        )
        .bind(organization_id)
        .bind(slug)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }

    pub async fn list_by_organization(
        pool: &sqlx::PgPool,
        organization_id: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Project>> {
        let projects = sqlx::query_as::<_, Project>(
            r#"
            SELECT id, organization_id, slug, name, platform, status, flags,
                   first_event_at, created_at, updated_at
            FROM projects
            WHERE organization_id = $1 AND status = 0
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(organization_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        Ok(projects)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        organization_id: i64,
        project: &CreateProject,
    ) -> anyhow::Result<Project> {
        let created = sqlx::query_as::<_, Project>(
            r#"
            INSERT INTO projects (organization_id, slug, name, platform, status, flags)
            VALUES ($1, $2, $3, $4, 0, 0)
            RETURNING id, organization_id, slug, name, platform, status, flags,
                      first_event_at, created_at, updated_at
            "#,
        )
        .bind(organization_id)
        .bind(&project.slug)
        .bind(&project.name)
        .bind(&project.platform)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }

    pub async fn update(
        pool: &sqlx::PgPool,
        id: i64,
        update: &UpdateProject,
    ) -> anyhow::Result<Option<Project>> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            UPDATE projects
            SET
                name = COALESCE($2, name),
                platform = COALESCE($3, platform),
                status = COALESCE($4, status),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, organization_id, slug, name, platform, status, flags,
                      first_event_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&update.name)
        .bind(&update.platform)
        .bind(update.status)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }

    pub async fn delete(pool: &sqlx::PgPool, id: i64) -> anyhow::Result<bool> {
        let result = sqlx::query(
            r#"
            UPDATE projects
            SET status = 1, updated_at = NOW()
            WHERE id = $1 AND status = 0
            "#,
        )
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn record_first_event(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            UPDATE projects
            SET first_event_at = COALESCE(first_event_at, NOW()),
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(pool)
        .await?;

        Ok(())
    }
}

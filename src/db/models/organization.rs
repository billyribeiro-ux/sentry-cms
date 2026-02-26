use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Organization {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub status: i32,
    pub flags: i64,
    pub is_test: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateOrganization {
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOrganization {
    pub name: Option<String>,
    pub status: Option<i32>,
}

impl Organization {
    pub async fn find_by_id(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<Option<Organization>> {
        let org = sqlx::query_as::<_, Organization>(
            r#"
            SELECT id, slug, name, status, flags, is_test, created_at, updated_at
            FROM organizations
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(org)
    }

    pub async fn find_by_slug(
        pool: &sqlx::PgPool,
        slug: &str,
    ) -> anyhow::Result<Option<Organization>> {
        let org = sqlx::query_as::<_, Organization>(
            r#"
            SELECT id, slug, name, status, flags, is_test, created_at, updated_at
            FROM organizations
            WHERE slug = $1
            "#,
        )
        .bind(slug)
        .fetch_optional(pool)
        .await?;

        Ok(org)
    }

    pub async fn list(
        pool: &sqlx::PgPool,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Organization>> {
        let orgs = sqlx::query_as::<_, Organization>(
            r#"
            SELECT id, slug, name, status, flags, is_test, created_at, updated_at
            FROM organizations
            WHERE status = 0
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        Ok(orgs)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        org: &CreateOrganization,
    ) -> anyhow::Result<Organization> {
        let created = sqlx::query_as::<_, Organization>(
            r#"
            INSERT INTO organizations (slug, name, status, flags, is_test)
            VALUES ($1, $2, 0, 0, false)
            RETURNING id, slug, name, status, flags, is_test, created_at, updated_at
            "#,
        )
        .bind(&org.slug)
        .bind(&org.name)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }

    pub async fn update(
        pool: &sqlx::PgPool,
        id: i64,
        update: &UpdateOrganization,
    ) -> anyhow::Result<Option<Organization>> {
        let org = sqlx::query_as::<_, Organization>(
            r#"
            UPDATE organizations
            SET 
                name = COALESCE($2, name),
                status = COALESCE($3, status),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, slug, name, status, flags, is_test, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&update.name)
        .bind(update.status)
        .fetch_optional(pool)
        .await?;

        Ok(org)
    }

    pub async fn delete(pool: &sqlx::PgPool, id: i64) -> anyhow::Result<bool> {
        let result = sqlx::query(
            r#"
            UPDATE organizations
            SET status = 1, updated_at = NOW()
            WHERE id = $1 AND status = 0
            "#,
        )
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

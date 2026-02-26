use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Team {
    pub id: i64,
    pub organization_id: i64,
    pub slug: String,
    pub name: String,
    pub status: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: i64,
    pub team_id: i64,
    pub organization_member_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateTeam {
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTeam {
    pub name: Option<String>,
}

impl Team {
    pub async fn find_by_id(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<Option<Team>> {
        let team = sqlx::query_as::<_, Team>(
            r#"
            SELECT id, organization_id, slug, name, status, created_at, updated_at
            FROM teams
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(team)
    }

    pub async fn find_by_org_and_slug(
        pool: &sqlx::PgPool,
        organization_id: i64,
        slug: &str,
    ) -> anyhow::Result<Option<Team>> {
        let team = sqlx::query_as::<_, Team>(
            r#"
            SELECT id, organization_id, slug, name, status, created_at, updated_at
            FROM teams
            WHERE organization_id = $1 AND slug = $2
            "#,
        )
        .bind(organization_id)
        .bind(slug)
        .fetch_optional(pool)
        .await?;

        Ok(team)
    }

    pub async fn list_by_organization(
        pool: &sqlx::PgPool,
        organization_id: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Team>> {
        let teams = sqlx::query_as::<_, Team>(
            r#"
            SELECT id, organization_id, slug, name, status, created_at, updated_at
            FROM teams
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

        Ok(teams)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        organization_id: i64,
        team: &CreateTeam,
    ) -> anyhow::Result<Team> {
        let created = sqlx::query_as::<_, Team>(
            r#"
            INSERT INTO teams (organization_id, slug, name, status)
            VALUES ($1, $2, $3, 0)
            RETURNING id, organization_id, slug, name, status, created_at, updated_at
            "#,
        )
        .bind(organization_id)
        .bind(&team.slug)
        .bind(&team.name)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }

    pub async fn update(
        pool: &sqlx::PgPool,
        id: i64,
        update: &UpdateTeam,
    ) -> anyhow::Result<Option<Team>> {
        let team = sqlx::query_as::<_, Team>(
            r#"
            UPDATE teams
            SET 
                name = COALESCE($2, name),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, organization_id, slug, name, status, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&update.name)
        .fetch_optional(pool)
        .await?;

        Ok(team)
    }

    pub async fn delete(pool: &sqlx::PgPool, id: i64) -> anyhow::Result<bool> {
        let result = sqlx::query(
            r#"
            UPDATE teams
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

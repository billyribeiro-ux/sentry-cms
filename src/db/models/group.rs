use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Group {
    pub id: i64,
    pub project_id: i64,
    pub short_id: Option<i64>,
    pub title: Option<String>,
    pub culprit: Option<String>,
    pub level: i32,
    pub status: i32,
    pub substatus: Option<i32>,
    pub priority: Option<i32>,
    pub times_seen: i32,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGroup {
    pub title: String,
    pub culprit: Option<String>,
    pub level: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGroup {
    pub status: Option<i32>,
    pub substatus: Option<i32>,
    pub priority: Option<i32>,
}

impl Group {
    pub async fn find_by_id(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<Option<Group>> {
        let group = sqlx::query_as::<_, Group>(
            r#"
            SELECT id, project_id, short_id, title, culprit, level, status, substatus,
                   priority, times_seen, first_seen, last_seen, resolved_at, created_at, updated_at
            FROM groups
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(group)
    }

    pub async fn find_by_short_id(
        pool: &sqlx::PgPool,
        project_id: i64,
        short_id: i64,
    ) -> anyhow::Result<Option<Group>> {
        let group = sqlx::query_as::<_, Group>(
            r#"
            SELECT id, project_id, short_id, title, culprit, level, status, substatus,
                   priority, times_seen, first_seen, last_seen, resolved_at, created_at, updated_at
            FROM groups
            WHERE project_id = $1 AND short_id = $2
            "#,
        )
        .bind(project_id)
        .bind(short_id)
        .fetch_optional(pool)
        .await?;

        Ok(group)
    }

    pub async fn list_by_project(
        pool: &sqlx::PgPool,
        project_id: i64,
        status: Option<i32>,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Group>> {
        let mut query = String::from(
            r#"
            SELECT id, project_id, short_id, title, culprit, level, status, substatus,
                   priority, times_seen, first_seen, last_seen, resolved_at, created_at, updated_at
            FROM groups
            WHERE project_id = $1
            "#,
        );

        if let Some(s) = status {
            query.push_str(&format!(" AND status = {} ", s));
        }

        query.push_str(" ORDER BY last_seen DESC LIMIT $2 OFFSET $3");

        let groups = sqlx::query_as::<_, Group>(&query)
            .bind(project_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

        Ok(groups)
    }

    pub async fn list_by_organization(
        pool: &sqlx::PgPool,
        organization_id: i64,
        status: Option<i32>,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Group>> {
        let mut query = String::from(
            r#"
            SELECT g.id, g.project_id, g.short_id, g.title, g.culprit, g.level,
                   g.status, g.substatus, g.priority, g.times_seen, g.first_seen,
                   g.last_seen, g.resolved_at, g.created_at, g.updated_at
            FROM groups g
            JOIN projects p ON g.project_id = p.id
            WHERE p.organization_id = $1
            "#,
        );

        if let Some(s) = status {
            query.push_str(&format!(" AND g.status = {} ", s));
        }

        query.push_str(" ORDER BY g.last_seen DESC LIMIT $2 OFFSET $3");

        let groups = sqlx::query_as::<_, Group>(&query)
            .bind(organization_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

        Ok(groups)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        id: i64,
        project_id: i64,
        group: &CreateGroup,
    ) -> anyhow::Result<Group> {
        let created = sqlx::query_as::<_, Group>(
            r#"
            INSERT INTO groups (id, project_id, short_id, title, culprit, level, status,
                               substatus, priority, times_seen, first_seen, last_seen)
            VALUES ($1, $2, nextval('group_short_id_seq'), $3, $4, $5, 0, NULL, NULL, 1, NOW(), NOW())
            RETURNING id, project_id, short_id, title, culprit, level, status, substatus,
                      priority, times_seen, first_seen, last_seen, resolved_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(project_id)
        .bind(&group.title)
        .bind(&group.culprit)
        .bind(group.level)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }

    pub async fn update(
        pool: &sqlx::PgPool,
        id: i64,
        update: &UpdateGroup,
    ) -> anyhow::Result<Option<Group>> {
        let group = sqlx::query_as::<_, Group>(
            r#"
            UPDATE groups
            SET 
                status = COALESCE($2, status),
                substatus = COALESCE($3, substatus),
                priority = COALESCE($4, priority),
                resolved_at = CASE 
                    WHEN $2 = 1 AND resolved_at IS NULL THEN NOW()
                    WHEN $2 = 0 THEN NULL
                    ELSE resolved_at
                END,
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, project_id, short_id, title, culprit, level, status, substatus,
                      priority, times_seen, first_seen, last_seen, resolved_at, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(update.status)
        .bind(update.substatus)
        .bind(update.priority)
        .fetch_optional(pool)
        .await?;

        Ok(group)
    }

    pub async fn increment_times_seen(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            UPDATE groups
            SET times_seen = times_seen + 1,
                last_seen = NOW(),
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

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct GroupHash {
    pub id: i64,
    pub project_id: i64,
    pub group_id: i64,
    pub hash: String,
    pub created_at: DateTime<Utc>,
}

impl GroupHash {
    pub async fn find_by_hash(
        pool: &sqlx::PgPool,
        project_id: i64,
        hash: &str,
    ) -> anyhow::Result<Option<GroupHash>> {
        let group_hash = sqlx::query_as::<_, GroupHash>(
            r#"
            SELECT id, project_id, group_id, hash, created_at
            FROM group_hashes
            WHERE project_id = $1 AND hash = $2
            "#,
        )
        .bind(project_id)
        .bind(hash)
        .fetch_optional(pool)
        .await?;

        Ok(group_hash)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        project_id: i64,
        group_id: i64,
        hash: &str,
    ) -> anyhow::Result<GroupHash> {
        let created = sqlx::query_as::<_, GroupHash>(
            r#"
            INSERT INTO group_hashes (project_id, group_id, hash)
            VALUES ($1, $2, $3)
            RETURNING id, project_id, group_id, hash, created_at
            "#,
        )
        .bind(project_id)
        .bind(group_id)
        .bind(hash)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }
}

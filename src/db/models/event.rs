use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    pub project_id: i64,
    pub group_id: Option<i64>,
    pub event_id: Uuid,
    pub event_data: Value,
    pub size_bytes: Option<i32>,
    pub timestamp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateEvent {
    pub project_id: i64,
    pub group_id: Option<i64>,
    pub event_id: Uuid,
    pub event_data: Value,
}

impl Event {
    pub async fn find_by_id(
        pool: &sqlx::PgPool,
        id: i64,
    ) -> anyhow::Result<Option<Event>> {
        let event = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
            FROM events
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(event)
    }

    pub async fn find_by_event_id(
        pool: &sqlx::PgPool,
        project_id: i64,
        event_id: Uuid,
    ) -> anyhow::Result<Option<Event>> {
        let event = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
            FROM events
            WHERE project_id = $1 AND event_id = $2
            "#,
        )
        .bind(project_id)
        .bind(event_id)
        .fetch_optional(pool)
        .await?;

        Ok(event)
    }

    pub async fn list_by_project(
        pool: &sqlx::PgPool,
        project_id: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Event>> {
        let events = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
            FROM events
            WHERE project_id = $1
            ORDER BY timestamp DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(project_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        Ok(events)
    }

    pub async fn list_by_group(
        pool: &sqlx::PgPool,
        group_id: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Event>> {
        let events = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
            FROM events
            WHERE group_id = $1
            ORDER BY timestamp DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(group_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        Ok(events)
    }

    pub async fn create(
        pool: &sqlx::PgPool,
        event: &CreateEvent,
    ) -> anyhow::Result<Event> {
        let size_bytes = event.event_data.to_string().len() as i32;
        
        let created = sqlx::query_as::<_, Event>(
            r#"
            INSERT INTO events (project_id, group_id, event_id, event_data, size_bytes, timestamp)
            VALUES ($1, $2, $3, $4, $5, NOW())
            RETURNING id, project_id, group_id, event_id, event_data, size_bytes, timestamp, created_at
            "#,
        )
        .bind(event.project_id)
        .bind(event.group_id)
        .bind(event.event_id)
        .bind(&event.event_data)
        .bind(size_bytes)
        .fetch_one(pool)
        .await?;

        Ok(created)
    }
}

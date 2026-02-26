use serde_json::Value;
use sqlx::PgPool;

use crate::db::models::{
    event::{CreateEvent, Event},
    group::{CreateGroup, Group, GroupHash},
    project::Project,
};
use crate::utils::hashing::calculate_event_hash;
use crate::utils::snowflake::generate_snowflake_id;

pub struct EventManager {
    pool: PgPool,
}

impl EventManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn ingest_event(
        &self,
        project_id: i64,
        event_data: Value,
    ) -> anyhow::Result<Event> {
        // Verify project exists
        let _project = Project::find_by_id(&self.pool, project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Project not found"))?;

        // Get or extract event_id
        let event_id = event_data
            .get("event_id")
            .and_then(|v| v.as_str())
            .map(|s| uuid::Uuid::parse_str(s).unwrap_or_else(|_| uuid::Uuid::new_v4()))
            .unwrap_or_else(uuid::Uuid::new_v4);

        // Calculate grouping hash
        let hash = calculate_event_hash(&event_data);

        // Find or create group
        let group = if let Some(group_hash) =
            GroupHash::find_by_hash(&self.pool, project_id, &hash).await?
        {
            // Update existing group
            Group::increment_times_seen(&self.pool, group_hash.group_id).await?;
            Group::find_by_id(&self.pool, group_hash.group_id).await?
        } else {
            // Create new group
            let title = event_data
                .get("title")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| "<unknown>".to_string());

            let culprit = event_data
                .get("culprit")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            let level = event_data
                .get("level")
                .and_then(|v| v.as_str())
                .map(|s| match s {
                    "debug" => 10,
                    "info" => 20,
                    "warning" => 30,
                    "error" => 40,
                    "fatal" => 50,
                    _ => 40,
                })
                .unwrap_or(40);

            let group_id = generate_snowflake_id();

            let group =
                Group::create(&self.pool, group_id, project_id, &CreateGroup { title, culprit, level })
                    .await?;

            // Create group hash
            GroupHash::create(&self.pool, project_id, group.id, &hash).await?;

            Some(group)
        };

        // Store the event
        let event = Event::create(
            &self.pool,
            &CreateEvent {
                project_id,
                group_id: group.as_ref().map(|g| g.id),
                event_id,
                event_data,
            },
        )
        .await?;

        // Record first event for project if needed
        if group.is_some() {
            Project::record_first_event(&self.pool, project_id).await?;
        }

        Ok(event)
    }
}

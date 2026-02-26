// Search functionality for issues and events
// This is a simplified search implementation

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub filters: Vec<SearchFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchFilter {
    pub field: String,
    pub operator: FilterOperator,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOperator {
    Eq,
    Neq,
    Gt,
    Gte,
    Lt,
    Lte,
    Contains,
    In,
}

impl FilterOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            FilterOperator::Eq => "=",
            FilterOperator::Neq => "!=",
            FilterOperator::Gt => ">",
            FilterOperator::Gte => ">=",
            FilterOperator::Lt => "<",
            FilterOperator::Lte => "<=",
            FilterOperator::Contains => "LIKE",
            FilterOperator::In => "IN",
        }
    }
}

/// Parse a search query string into structured filters
pub fn parse_search_query(query: &str) -> SearchQuery {
    let mut filters = Vec::new();
    let mut remaining = query.to_string();

    // Simple parser for key:value pairs
    while let Some(pos) = remaining.find(':') {
        let key = remaining[..pos].trim().to_string();
        let rest = &remaining[pos + 1..];

        // Find end of value (space or end of string)
        let value_end = rest.find(' ').unwrap_or(rest.len());
        let value = rest[..value_end].trim().to_string();

        if !key.is_empty() && !value.is_empty() {
            filters.push(SearchFilter {
                field: key,
                operator: FilterOperator::Eq,
                value,
            });
        }

        if value_end < rest.len() {
            remaining = rest[value_end + 1..].to_string();
        } else {
            break;
        }
    }

    SearchQuery {
        query: remaining.trim().to_string(),
        filters,
    }
}

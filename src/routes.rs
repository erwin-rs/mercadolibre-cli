//! Read-only operations backed by documented, fixed paths.
use crate::client::{Api, segment};
use anyhow::{Result, anyhow};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
pub struct Route {
    path: String,
    query: Vec<String>,
    fixed: Value,
    headers: Value,
}

static ROUTES: LazyLock<HashMap<String, Route>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("data/routes.json")).expect("embedded route table")
});

pub fn find(name: &str) -> Option<&'static Route> {
    ROUTES.get(name)
}

impl Route {
    fn build(&self, args: &Value) -> Result<(String, Value)> {
        let mut path = String::new();
        for part in self.path.split('/').skip(1) {
            path.push('/');
            if let Some(key) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                path.push_str(segment(args[key].as_str().unwrap_or_default())?);
            } else {
                path.push_str(part);
            }
        }
        let mut query = self.fixed.clone();
        for key in &self.query {
            query[key] = args.get(key).ok_or_else(|| anyhow!("Falta {key}"))?.clone();
        }
        Ok((path, query))
    }

    pub async fn run(&self, api: &Api, args: &Value) -> Result<Value> {
        let (path, query) = self.build(args)?;
        api.request("GET", &path, query, Value::Null, self.headers.clone())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        http::{HeaderMap, Uri},
        routing::get,
    };
    use serde_json::json;
    #[tokio::test]
    async fn every_route_uses_validated_ids_and_documented_arguments() -> Result<()> {
        let app=Router::new().fallback(get(|uri:Uri,headers:HeaderMap|async move{
            Json(json!({"path":uri.path(),"query":uri.query(),"shipping":headers.get("x-format-new").is_some(),"ads":headers.get("api-version").is_some()}))
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let api = Api::mock(&format!("http://{}", listener.local_addr()?), "fake");
        let task = tokio::spawn(async move { axum::serve(listener, app).await });
        let server = crate::server::Server::new(true)?;
        for (name, route) in ROUTES.iter() {
            let tool = server
                .tools()
                .iter()
                .find(|t| t.name.as_ref() == name)
                .unwrap();
            let mut args = serde_json::Map::new();
            for key in tool.input_schema["properties"].as_object().unwrap().keys() {
                args.insert(
                    key.clone(),
                    match key.as_str() {
                        "last" => json!(7),
                        "price" => json!(22.5),
                        "q" => json!("café & té"),
                        "product_id" => json!("PADS"),
                        _ => json!("123"),
                    },
                );
            }
            let validated = server.arguments(name, Some(args))?;
            let response = crate::tools::call(&api, name, &validated, true).await?;
            assert_eq!(response["shipping"], route.path.starts_with("/shipments/"));
            assert_eq!(response["ads"], route.path.starts_with("/advertising/"));
            assert!(!response["path"].as_str().unwrap().contains('%'));
            if name == "meli_predict_category" {
                assert_eq!(response["query"], "q=caf%C3%A9+%26+t%C3%A9");
            }
            if name == "meli_claim_returns" {
                assert_eq!(response["path"], "/post-purchase/v2/claims/123/returns");
            }
            if name == "meli_item_visits" {
                assert_eq!(response["query"], "unit=day&last=7");
            }
        }
        task.abort();
        assert!(
            find("meli_item_prices")
                .unwrap()
                .build(&json!({"item_id":"../other"}))
                .is_err()
        );
        Ok(())
    }
}

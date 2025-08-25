use std::collections::HashMap;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use anyhow::Result;

pub struct MoneroClient {
    client: Client,
    url: String,
    username: String,
    password: String,
}

impl MoneroClient {
    pub fn new(url: String, username: String, password: String) -> Self {
        Self {
            client: Client::new(),
            url,
            username,
            password,
        }
    }

    async fn call<T>(&self, method: &str, params: Option<Value>) -> Result<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        let request = JsonRpcRequest {
            jsonrpc: "2.0",
            id: "1",
            method: method.to_string(),
            params,
        };

        let response = self.client
            .post(&self.url)
            .json(&request)
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await?
            .json::<JsonRpcResponse<T>>()
            .await?;

        Ok(response.result)
    }

    pub async fn check_transaction_confirmation(&self, tx_hash: &str) -> Result<bool> {
        #[derive(Debug, Serialize)]
        struct GetTxParams {
            tx_hash: String,
        }

        #[derive(Debug, Deserialize)]
        struct TransactionInfo {
            confirmed: bool,
        }

        let params = HashMap::from([("tx_hash", tx_hash)]);
        let tx_info: TransactionInfo = self.call("get_transaction", Some(serde_json::to_value(params)?)).await?;
        
        Ok(tx_info.confirmed)
    }
}

#[derive(Debug, Serialize)]
struct JsonRpcRequest {
    jsonrpc: &'static str,
    id: &'static str,
    method: String,
    params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct JsonRpcResponse<T> {
    result: T,
}

// Make the type aliases available
use serde_json::Value;
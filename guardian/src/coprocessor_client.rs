use anyhow::Result;
use serde::{Deserialize, Serialize};

type Key = [u8; 32];

#[derive(Debug, Serialize)]
pub struct DecryptRequest {
    pub ct: String, // base64 encoded 8KiB ciphertext
}

#[derive(Debug, Deserialize)]
pub struct DecryptResponse {
    pub bit: u8,    // 0 or 1
    pub key: String, // hex encoded 32 byte key
}

pub struct CoprocessorClient {
    url: String,
    client: reqwest::Client,
}

impl CoprocessorClient {
    pub fn new(url: String) -> Self {
        Self {
            url,
            client: reqwest::Client::new(),
        }
    }

    pub async fn decrypt(&self, ciphertext: &[u8]) -> Result<(bool, Key)> {
        let ct_base64 = base64::encode(ciphertext);
        
        let request = DecryptRequest { ct: ct_base64 };
        let response = self.client
            .post(format!("{}/decrypt", self.url))
            .json(&request)
            .send()
            .await?
            .json::<DecryptResponse>()
            .await?;

        let bit = response.bit == 1;
        let key_bytes = hex::decode(response.key)?;
        let key: Key = key_bytes.try_into().map_err(|_| anyhow::anyhow!("Invalid key length"))?;

        Ok((bit, key))
    }
}
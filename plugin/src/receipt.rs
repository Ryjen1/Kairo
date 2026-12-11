use aomi_sdk::{Ctx, Outcome, Result, Tool, err, http};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetReceiptArgs {
    /// An existing public receipt hash (0x-prefixed, 32 bytes hex).
    pub hash: String,
}

pub struct GetReceipt;

impl Tool for GetReceipt {
    type Args = GetReceiptArgs;
    const NAME: &'static str = "get_receipt";
    const DESCRIPTION: &'static str = "Read an existing public kairo receipt by hash. Does not \
        create or update it; approval alone is not evidence of on-chain execution.";

    async fn run(args: Self::Args, _ctx: &Ctx) -> Result<Outcome> {
        let hash = args.hash;
        if !hash.strip_prefix("0x").is_some_and(|digits| {
            digits.len() == 64 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        }) {
            return Err(err("invalid_args", "hash must be 0x plus 64 hex digits"));
        }

        let response = http::get(format!("https://kairo.dev/api/receipts/{hash}"))
            .header("accept", "application/json")
            .send()
            .await
            .map_err(|_| err("upstream_http", "Could not reach the kairo receipt API"))?;
        let status = response.status();
        if status == 404
            && response
                .json::<Value>()
                .is_ok_and(|body| body["error"] == "not found")
        {
            return Err(err("receipt_not_found", "No public receipt with that hash"));
        }
        if !(200..300).contains(&status) {
            return Err(err(
                "upstream_status",
                format!("The kairo receipt API returned HTTP {status}"),
            ));
        }

        let receipt: Value = response.json()?;
        if !receipt["hash"]
            .as_str()
            .is_some_and(|returned| returned.eq_ignore_ascii_case(&hash))
        {
            return Err(err(
                "upstream_shape",
                "The receipt response did not match the hash",
            ));
        }
        Ok(Outcome::data(receipt))
    }
}

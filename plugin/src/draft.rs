use crate::address;
use aomi_sdk::{Ctx, Outcome, Result, Tool, err};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProposeActionArgs {
    /// One of: rebalance, claim_rewards, swap, add_liquidity, remove_liquidity, vote_for_gauge.
    pub kind: String,
    /// EVM wallet address (0x-prefixed, 40 hex digits).
    pub wallet: String,
    /// Human-readable one-line summary for the unsaved draft.
    pub summary: String,
    /// Source pool address for a rebalance.
    pub from_pool: Option<String>,
    /// Destination pool address for a rebalance.
    pub to_pool: Option<String>,
    /// Pool address for claim_rewards, add_liquidity, or remove_liquidity.
    pub pool: Option<String>,
    /// Gauge address for vote_for_gauge.
    pub gauge: Option<String>,
    /// USD value for rebalance, add_liquidity, or remove_liquidity.
    pub amount_usd: Option<f64>,
    /// Estimated APR delta in basis points for rebalance (legacy default: 0).
    pub projected_apr_delta_bps: Option<u32>,
    /// Estimated impermanent loss in basis points for rebalance.
    pub projected_impermanent_loss_bps: Option<u32>,
    /// Estimated reward USD for claim_rewards.
    pub estimated_reward_usd: Option<f64>,
    /// Input token address for swap.
    pub token_in: Option<String>,
    /// Output token address for swap.
    pub token_out: Option<String>,
    /// Input value in USD for swap.
    pub amount_in_usd: Option<f64>,
    /// Estimated output value in USD for swap.
    pub expected_amount_out_usd: Option<f64>,
    /// Slippage in basis points for swap (legacy default: 50).
    pub slippage_bps: Option<u32>,
    /// Vote weight in basis points for vote_for_gauge (0–10000).
    pub weight_bps: Option<u32>,
}

pub struct ProposeAction;

impl Tool for ProposeAction {
    type Args = ProposeActionArgs;
    const NAME: &'static str = "propose_action";
    const DESCRIPTION: &'static str = "Draft an Aerodrome action without saving it. Does not \
        simulate, check policy, approve, create a receipt, sign, or execute anything.";

    async fn run(args: Self::Args, _ctx: &Ctx) -> Result<Outcome> {
        address(&args.wallet, "wallet")?;
        if args.summary.trim().is_empty() {
            return Err(err("invalid_args", "summary cannot be empty"));
        }
        let kind = args.kind.as_str();
        let mut draft = json!({"kind": kind, "wallet": args.wallet, "summary": args.summary});
        let required_address = |value: Option<String>, field| -> Result<String> {
            let value = required(kind, field, value)?;
            address(&value, field)?;
            Ok(value)
        };

        match kind {
            "rebalance" => {
                draft["fromPool"] = json!(required_address(args.from_pool, "from_pool")?);
                draft["toPool"] = json!(required_address(args.to_pool, "to_pool")?);
                draft["amountUsd"] = json!(required(kind, "amount_usd", args.amount_usd)?);
                draft["projectedAprDeltaBps"] = json!(args.projected_apr_delta_bps.unwrap_or(0));
                if let Some(loss) = args.projected_impermanent_loss_bps {
                    draft["projectedImpermanentLossBps"] = json!(loss);
                }
            }
            "claim_rewards" => {
                draft["pool"] = json!(required_address(args.pool, "pool")?);
                draft["estimatedRewardUsd"] = json!(required(
                    kind,
                    "estimated_reward_usd",
                    args.estimated_reward_usd
                )?);
            }
            "swap" => {
                draft["tokenIn"] = json!(required_address(args.token_in, "token_in")?);
                draft["tokenOut"] = json!(required_address(args.token_out, "token_out")?);
                draft["amountInUsd"] = json!(required(kind, "amount_in_usd", args.amount_in_usd)?);
                draft["expectedAmountOutUsd"] = json!(required(
                    kind,
                    "expected_amount_out_usd",
                    args.expected_amount_out_usd
                )?);
                draft["slippageBps"] = json!(args.slippage_bps.unwrap_or(50));
            }
            "add_liquidity" | "remove_liquidity" => {
                draft["pool"] = json!(required_address(args.pool, "pool")?);
                draft["amountUsd"] = json!(required(kind, "amount_usd", args.amount_usd)?);
            }
            "vote_for_gauge" => {
                draft["gauge"] = json!(required_address(args.gauge, "gauge")?);
                let weight = required(kind, "weight_bps", args.weight_bps)?;
                if weight > 10_000 {
                    return Err(err("invalid_args", "weight_bps must be 0..=10000"));
                }
                draft["weightBps"] = json!(weight);
            }
            _ => return Err(err("invalid_args", "unsupported action kind")),
        }

        Ok(Outcome::data(json!({
            "status": "draft",
            "saved": false,
            "executed": false,
            "draft": draft,
        })))
    }
}

fn required<T>(kind: &str, field: &str, value: Option<T>) -> Result<T> {
    value.ok_or_else(|| err("invalid_args", format!("{kind} requires {field}")))
}

use crate::address;
use alloy_primitives::{Address, U256, U512, address, hex};
use alloy_sol_types::{SolCall, sol};
use aomi_sdk::{Ctx, Outcome, Result, Tool, chain, err, http};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, hash_map::Entry};

// View-only slices of packages/sdk/src/aerodrome/abi.ts. No write ABI is exported.
sol! {
    function getPool(address tokenA, address tokenB, bool stable) external view returns (address);
    function gauges(address pool) external view returns (address);
    function balanceOf(address account) external view returns (uint256);
    function earned(address account) external view returns (uint256);
    function symbol() external view returns (string);
    function stable() external view returns (bool);
    function token0() external view returns (address);
    function token1() external view returns (address);
    function getReserves() external view returns (uint256 reserve0, uint256 reserve1, uint256 timestamp);
    function totalSupply() external view returns (uint256);
    function decimals() external view returns (uint8);
}

const BASE: u64 = 8453;
const FACTORY: Address = address!("420dd381b31aef6683db6b902084cb0ffece40da");
const VOTER: Address = address!("16613524e02ad97edfef371bc883f2f5d6c480a5");

#[derive(Clone, Copy)]
struct Token {
    symbol: &'static str,
    address: Address,
    fallback_usd: f64,
}

impl Token {
    const fn new(symbol: &'static str, address: Address, fallback_usd: f64) -> Self {
        Self {
            symbol,
            address,
            fallback_usd,
        }
    }
}

// Same Base tokens and static USD fallbacks as the legacy reader.
const WETH: Token = Token::new(
    "WETH",
    address!("4200000000000000000000000000000000000006"),
    3500.0,
);
const USDC: Token = Token::new(
    "USDC",
    address!("833589fcd6edb6e08f4c7c32d4f71b54bda02913"),
    1.0,
);
const USDBC: Token = Token::new(
    "USDbC",
    address!("d9aaec86b65d86f6a7b5b1b0c42ffa531710b6ca"),
    1.0,
);
const CBETH: Token = Token::new(
    "cbETH",
    address!("2ae3f1ec7f1f5012cfeab0185bfc7aa3cf0dec22"),
    3600.0,
);
const AERO: Token = Token::new(
    "AERO",
    address!("940181a94a35a4569e4529a3cdfb74e38fd98631"),
    0.85,
);

type Pair = (Token, Token, bool);
const PAIRS: [Pair; 6] = [
    (WETH, USDC, false),
    (WETH, USDC, true),
    (CBETH, WETH, false),
    (USDC, USDBC, true),
    (WETH, AERO, false),
    (USDC, AERO, false),
];

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WalletOnlyArgs {
    /// Public Base wallet address (0x-prefixed, 40 hex digits).
    pub wallet: String,
}

pub struct GetPositions;

impl Tool for GetPositions {
    type Args = WalletOnlyArgs;
    const NAME: &'static str = "get_positions";
    const DESCRIPTION: &'static str = "Read wallet and staked Aerodrome LP positions for six curated \
        pairs on Base. Shows LP balances, earned AERO, pool share, estimated USD value, and any \
        failed reads. An incomplete empty result does not mean the wallet has no positions.";

    async fn run(args: Self::Args, _ctx: &Ctx) -> Result<Outcome> {
        let wallet = address(&args.wallet, "wallet")?;
        let mut positions = Vec::new();
        let mut failures = Vec::new();
        let mut prices = HashMap::new();
        for pair in PAIRS {
            let mut scan = PairScan {
                pair,
                pool: None,
                failures: &mut failures,
            };
            if let Some(position) = scan.position(wallet, &mut prices).await {
                positions.push(position);
            }
        }
        Ok(Outcome::data(json!({
            "positions": positions,
            "complete": failures.is_empty(),
            "failures": failures,
        })))
    }
}

#[derive(Serialize)]
struct Failure {
    pair: String,
    stable: bool,
    pool: Option<String>,
    read: &'static str,
    code: String,
}

type LivePrices = HashMap<Address, Option<f64>>;

struct PairScan<'a> {
    pair: Pair,
    pool: Option<Address>,
    failures: &'a mut Vec<Failure>,
}

impl PairScan<'_> {
    fn fail(&mut self, read: &'static str, code: impl Into<String>) {
        let (a, b, stable) = self.pair;
        self.failures.push(Failure {
            pair: format!("{}/{}", a.symbol, b.symbol),
            stable,
            pool: self.pool.map(|pool| pool.to_checksum(None)),
            read,
            code: code.into(),
        });
    }

    async fn read<C: SolCall>(
        &mut self,
        field: &'static str,
        to: Address,
        call: C,
    ) -> Option<C::Return> {
        match read_contract(to, call).await {
            Ok(value) => Some(value),
            Err(error) => {
                self.fail(field, error.code);
                None
            }
        }
    }

    async fn position(&mut self, wallet: Address, prices: &mut LivePrices) -> Option<Value> {
        let (a, b, stable) = self.pair;
        let pool = self
            .read(
                "factory.getPool",
                FACTORY,
                getPoolCall {
                    tokenA: a.address,
                    tokenB: b.address,
                    stable,
                },
            )
            .await?;
        if pool.is_zero() {
            return None; // Verified absence, not a failed factory lookup.
        }
        self.pool = Some(pool);

        let held = self
            .read("pool.balanceOf", pool, balanceOfCall { account: wallet })
            .await?;
        let gauge = self
            .read("voter.gauges", VOTER, gaugesCall { pool })
            .await?;
        let staked = if gauge.is_zero() {
            U256::ZERO
        } else {
            self.read("gauge.balanceOf", gauge, balanceOfCall { account: wallet })
                .await?
        };
        let Some(total) = held.checked_add(staked) else {
            self.fail("lpBalanceTotal", "inconsistent_pool_state");
            return None;
        };
        if total.is_zero() {
            return None; // Both wallet and staked LP balances are known to be zero.
        }

        let symbol = self.read("pool.symbol", pool, symbolCall {}).await?;
        let is_stable = self.read("pool.stable", pool, stableCall {}).await?;
        let token0 = self.read("pool.token0", pool, token0Call {}).await?;
        let token1 = self.read("pool.token1", pool, token1Call {}).await?;
        let (token_0, token_1) = match (token0, token1) {
            (left, right) if is_stable == stable && (left, right) == (a.address, b.address) => {
                (a, b)
            }
            (left, right) if is_stable == stable && (left, right) == (b.address, a.address) => {
                (b, a)
            }
            _ => {
                self.fail("pool.metadata", "unexpected_pool");
                return None;
            }
        };
        let reserves = self
            .read("pool.getReserves", pool, getReservesCall {})
            .await?;
        let supply = self
            .read("pool.totalSupply", pool, totalSupplyCall {})
            .await?;
        if total > supply {
            self.fail("pool.totalSupply", "inconsistent_pool_state");
            return None;
        }
        let share_bps =
            (U512::from(total) * U512::from(10_000u32) / U512::from(supply)).to::<u32>();
        let symbol0 = self.read("token0.symbol", token0, symbolCall {}).await?;
        let decimals0 = self
            .read("token0.decimals", token0, decimalsCall {})
            .await?;
        let symbol1 = self.read("token1.symbol", token1, symbolCall {}).await?;
        let decimals1 = self
            .read("token1.decimals", token1, decimalsCall {})
            .await?;

        let earned = if gauge.is_zero() {
            Some(U256::ZERO)
        } else {
            self.read("gauge.earned", gauge, earnedCall { account: wallet })
                .await
        };
        let price0 = self.price(token_0, prices, "token0.price").await;
        let price1 = self.price(token_1, prices, "token1.price").await;
        let reserve_usd = |reserve: U256, decimals: u8, price: f64| {
            f64::from(reserve) / 10_f64.powi(i32::from(decimals)) * price
        };
        let tvl = reserve_usd(reserves.reserve0, decimals0, price0)
            + reserve_usd(reserves.reserve1, decimals1, price1);
        let value = tvl * (f64::from(share_bps) / 10_000.0);
        let value_usd = if value.is_finite() {
            Some(value)
        } else {
            self.fail("valueUsd", "invalid_valuation");
            None
        };

        Some(json!({
            "pool": {
                "address": pool.to_checksum(None),
                "symbol": symbol,
                "stable": is_stable,
                "token0": {"address": token0.to_checksum(None), "symbol": symbol0, "decimals": decimals0},
                "token1": {"address": token1.to_checksum(None), "symbol": symbol1, "decimals": decimals1},
                "reserve0": reserves.reserve0.to_string(),
                "reserve1": reserves.reserve1.to_string(),
                "totalSupply": supply.to_string(),
            },
            "lpBalanceWallet": held.to_string(),
            "lpBalanceStaked": staked.to_string(),
            "lpBalanceTotal": total.to_string(),
            "gauge": gauge.to_checksum(None),
            "earnedAero": earned.map(|amount| amount.to_string()),
            "shareBps": share_bps,
            "valueUsd": value_usd,
        }))
    }

    async fn price(&mut self, token: Token, prices: &mut LivePrices, field: &'static str) -> f64 {
        let live = match prices.entry(token.address) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => *entry.insert(live_price(token.address).await),
        };
        live.unwrap_or_else(|| {
            self.fail(field, "static_price_fallback");
            token.fallback_usd
        })
    }
}

async fn read_contract<C: SolCall>(to: Address, call: C) -> Result<C::Return> {
    let result = chain::evm(BASE)
        .call(json!({"to": format!("{to:#x}"), "data": hex::encode_prefixed(call.abi_encode())}))
        .await?;
    let malformed = || err("invalid_chain_reply", "Could not decode the contract reply");
    let data = result
        .as_str()
        .and_then(|hex| hex.strip_prefix("0x"))
        .ok_or_else(malformed)?;
    let data = hex::decode(data).map_err(|_| malformed())?;
    C::abi_decode_returns_validate(&data).map_err(|_| malformed())
}

async fn live_price(token: Address) -> Option<f64> {
    let key = format!("base:{token:#x}");
    let response = http::get(format!("https://coins.llama.fi/prices/current/{key}"))
        .header("accept", "application/json")
        .send()
        .await
        .ok()?;
    if !(200..300).contains(&response.status()) {
        return None;
    }
    response.json::<Value>().ok()?["coins"][key]["price"]
        .as_f64()
        .filter(|price| price.is_finite() && *price > 0.0)
}

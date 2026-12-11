use alloy_primitives::Address;
use aomi_sdk::{Result, err};

mod draft;
mod positions;
mod receipt;

aomi_sdk::package!(
    positions::GetPositions,
    draft::ProposeAction,
    receipt::GetReceipt
);

fn address(value: &str, field: &str) -> Result<Address> {
    if value.starts_with("0x")
        && value.len() == 42
        && let Ok(address) = value.parse()
    {
        return Ok(address);
    }
    Err(err(
        "invalid_args",
        format!("{field} must be a 0x-prefixed, 40-digit hex address"),
    ))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn fixtures() {
        aomi_sdk::testing::run_fixtures!("fixtures");
    }
}

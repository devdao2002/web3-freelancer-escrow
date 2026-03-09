pub const PLATFORM_FEE_BPS: u64 = 300;
pub const BPS_DENOMINATOR: u64 = 10_000;

pub fn platform_fee(amount: u64) -> (u64, u64) {
    let fee = amount * PLATFORM_FEE_BPS / BPS_DENOMINATOR;
    (fee, amount - fee)
}
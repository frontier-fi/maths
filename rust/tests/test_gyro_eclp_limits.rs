use alloy_primitives::{I256, U256};
use balancer_maths_rust::pools::gyro::gyro_eclp_math::{
    calculate_invariant_with_error, DerivedEclpParams, EclpParams, Vector2,
};
use balancer_maths_rust::PoolError;

fn calculate_circular_invariant(
    balances: [U256; 2],
    numerator: i64,
    denominator: i64,
) -> Result<(I256, I256), PoolError> {
    let one = I256::try_from(10u128.pow(18)).unwrap();
    let one_xp = I256::try_from(10u128.pow(38)).unwrap();
    // The ratio is the tangent of half the angle of tauBeta from the y-axis.
    let x = I256::try_from(2 * numerator * denominator).unwrap();
    let y = I256::try_from(denominator.pow(2) - numerator.pow(2)).unwrap();
    let length = I256::try_from(denominator.pow(2) + numerator.pow(2)).unwrap();
    let three = I256::try_from(3).unwrap();
    let four = I256::try_from(4).unwrap();
    let five = I256::try_from(5).unwrap();
    let tau_alpha = Vector2 {
        x: three * one_xp / five,
        y: four * one_xp / five,
    };
    let tau_beta = Vector2 {
        x: x * one_xp / length,
        y: y * one_xp / length,
    };
    let params = EclpParams {
        alpha: three * one / four,
        beta: x * one / y,
        c: one,
        s: I256::ZERO,
        lambda: one,
    };
    let derived = DerivedEclpParams {
        u: I256::ZERO,
        v: tau_alpha.y,
        w: I256::ZERO,
        z: tau_beta.x,
        d_sq: one_xp,
        tau_alpha,
        tau_beta,
    };
    calculate_invariant_with_error(&balances, &params, &derived)
}

#[test]
fn balance_limit() {
    let balance = U256::from(5 * 10u128.pow(33));

    calculate_circular_invariant([balance, balance], 1, 2).unwrap();
    assert!(matches!(
        calculate_circular_invariant([balance, balance + U256::ONE], 1, 2),
        Err(PoolError::InvalidInput(message)) if message == "Max assets exceeded"
    ));
}

#[test]
fn invariant_limit() {
    let balance = U256::from(2 * 10u128.pow(33));
    let excessive_balance = U256::from(21 * 10u128.pow(32));
    let (invariant, error) = calculate_circular_invariant([balance, balance], 1000, 2999).unwrap();
    let upper_bound = invariant + error;

    assert!(I256::try_from(3 * 10u128.pow(36)).unwrap() < upper_bound);
    assert!(upper_bound <= I256::try_from(3 * 10u128.pow(37)).unwrap());
    assert!(matches!(
        calculate_circular_invariant([excessive_balance; 2], 1000, 2999),
        Err(PoolError::InvalidInput(message)) if message == "Max invariant exceeded"
    ));
}

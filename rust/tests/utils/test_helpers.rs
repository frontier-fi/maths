//! Shared test helper functions for pool state conversion and utilities

use crate::utils::read_test_data::SupportedPool;
use balancer_maths_rust::common::types::{PoolState, PoolStateOrBuffer};
use balancer_maths_rust::pools::buffer::{BufferImmutable, BufferMutable, BufferState};
use balancer_maths_rust::pools::gyro::{GyroECLPImmutable, GyroECLPState};
use balancer_maths_rust::pools::stable::{StableMutable, StableState};
use balancer_maths_rust::pools::weighted::WeightedState;

/// Convert a SupportedPool from test data to a PoolStateOrBuffer for the vault
/// Returns PoolState for normal pools and BufferState for Buffer pools
pub fn convert_to_pool_state(pool: &SupportedPool) -> PoolStateOrBuffer {
    match pool {
        SupportedPool::Weighted(weighted_pool) => {
            let weighted_state = WeightedState {
                base: weighted_pool.state.base.clone(),
                weights: weighted_pool.state.weights.clone(),
                pool_version: weighted_pool.state.pool_version,
                min_token_balances: weighted_pool.state.min_token_balances.clone(),
            };
            PoolStateOrBuffer::Pool(Box::new(PoolState::Weighted(weighted_state)))
        }
        SupportedPool::Stable(stable_pool) => {
            let stable_state = StableState {
                base: stable_pool.state.base.clone(),
                mutable: StableMutable {
                    amp: stable_pool.state.mutable.amp,
                },
            };
            PoolStateOrBuffer::Pool(Box::new(PoolState::Stable(stable_state)))
        }
        SupportedPool::GyroECLP(gyro_eclp_pool) => {
            let gyro_eclp_state = GyroECLPState {
                base: gyro_eclp_pool.state.base.clone(),
                immutable: GyroECLPImmutable {
                    alpha: gyro_eclp_pool.state.immutable.alpha,
                    beta: gyro_eclp_pool.state.immutable.beta,
                    c: gyro_eclp_pool.state.immutable.c,
                    s: gyro_eclp_pool.state.immutable.s,
                    lambda: gyro_eclp_pool.state.immutable.lambda,
                    tau_alpha_x: gyro_eclp_pool.state.immutable.tau_alpha_x,
                    tau_alpha_y: gyro_eclp_pool.state.immutable.tau_alpha_y,
                    tau_beta_x: gyro_eclp_pool.state.immutable.tau_beta_x,
                    tau_beta_y: gyro_eclp_pool.state.immutable.tau_beta_y,
                    u: gyro_eclp_pool.state.immutable.u,
                    v: gyro_eclp_pool.state.immutable.v,
                    w: gyro_eclp_pool.state.immutable.w,
                    z: gyro_eclp_pool.state.immutable.z,
                    d_sq: gyro_eclp_pool.state.immutable.d_sq,
                },
            };
            PoolStateOrBuffer::Pool(Box::new(PoolState::GyroECLP(gyro_eclp_state)))
        }
        SupportedPool::Buffer(buffer_pool) => {
            let buffer_state = BufferState {
                base: buffer_pool.state.base.clone(),
                mutable: BufferMutable {
                    rate: buffer_pool.state.mutable.rate,
                    max_deposit: buffer_pool.state.mutable.max_deposit,
                    max_mint: buffer_pool.state.mutable.max_mint,
                },
                immutable: BufferImmutable {
                    pool_address: buffer_pool.state.immutable.pool_address.clone(),
                    tokens: buffer_pool.state.immutable.tokens.clone(),
                },
            };
            PoolStateOrBuffer::Buffer(Box::new(buffer_state))
        } // Add other pool types here as they are implemented
    }
}

/// Get the pool address from a SupportedPool
#[allow(dead_code)]
pub fn get_pool_address(pool: &SupportedPool) -> String {
    match pool {
        SupportedPool::Weighted(weighted_pool) => weighted_pool.base.pool_address.clone(),
        SupportedPool::Stable(stable_pool) => stable_pool.base.pool_address.clone(),
        SupportedPool::GyroECLP(gyro_eclp_pool) => gyro_eclp_pool.base.pool_address.clone(),
        SupportedPool::Buffer(buffer_pool) => buffer_pool.base.pool_address.clone(),
        // Add other pool types here as they are implemented
    }
}

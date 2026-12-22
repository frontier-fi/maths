//! Read and parse test data from JSON files

use alloy_primitives::{I256, U256};
use balancer_maths_rust::common::types::BasePoolState;
use balancer_maths_rust::pools::weighted::weighted_data::WeightedState;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Stable pool state for test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StableState {
    pub base: BasePoolState,
    pub mutable: StableMutable,
}

/// Stable pool mutable state for test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StableMutable {
    pub amp: U256,
}

/// Gyro ECLP immutable state for test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GyroECLPImmutable {
    pub alpha: I256,
    pub beta: I256,
    pub c: I256,
    pub s: I256,
    pub lambda: I256,
    pub tau_alpha_x: I256,
    pub tau_alpha_y: I256,
    pub tau_beta_x: I256,
    pub tau_beta_y: I256,
    pub u: I256,
    pub v: I256,
    pub w: I256,
    pub z: I256,
    pub d_sq: I256,
}

/// Gyro ECLP state for test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GyroECLPState {
    pub base: BasePoolState,
    pub immutable: GyroECLPImmutable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferMutable {
    pub rate: U256,
    #[serde(rename = "maxDeposit")]
    pub max_deposit: Option<U256>,
    #[serde(rename = "maxMint")]
    pub max_mint: Option<U256>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferImmutable {
    #[serde(rename = "poolAddress")]
    pub pool_address: String,
    pub tokens: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferState {
    pub base: BasePoolState,
    pub mutable: BufferMutable,
    pub immutable: BufferImmutable,
}

/// Base pool information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolBase {
    pub chain_id: u64,
    pub block_number: u64,
    pub pool_address: String,
}

/// Weighted pool with base information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightedPool {
    #[serde(flatten)]
    pub base: PoolBase,
    #[serde(flatten)]
    pub state: WeightedState,
}

/// Stable pool with base information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StablePool {
    #[serde(flatten)]
    pub base: PoolBase,
    #[serde(flatten)]
    pub state: StableState,
}

/// Gyro ECLP pool with base information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GyroECLPPool {
    #[serde(flatten)]
    pub base: PoolBase,
    #[serde(flatten)]
    pub state: GyroECLPState,
}

/// Buffer pool with base information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferPool {
    #[serde(flatten)]
    pub base: PoolBase,
    #[serde(flatten)]
    pub state: BufferState,
}

/// Supported pool types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum SupportedPool {
    Weighted(WeightedPool),
    Stable(StablePool),
    GyroECLP(GyroECLPPool),
    Buffer(BufferPool),
    // Add other pool types as needed
}

/// Swap test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Swap {
    pub swap_kind: u8,
    pub amount_raw: U256,
    pub output_raw: U256,
    pub token_in: String,
    pub token_out: String,
    pub test: String,
}

/// Add liquidity test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Add {
    pub kind: u8,
    pub input_amounts_raw: Vec<U256>,
    pub bpt_out_raw: U256,
    pub test: String,
}

/// Remove liquidity test data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Remove {
    pub kind: u8,
    pub amounts_out_raw: Vec<U256>,
    pub bpt_in_raw: U256,
    pub test: String,
}

/// Complete test data structure
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TestData {
    pub swaps: Vec<Swap>,
    pub adds: Vec<Add>,
    pub removes: Vec<Remove>,
    pub pools: HashMap<String, SupportedPool>,
}

/// Raw JSON structure for parsing
#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawTestFile {
    swaps: Option<Vec<RawSwap>>,
    adds: Option<Vec<RawAdd>>,
    removes: Option<Vec<RawRemove>>,
    pool: RawPool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawSwap {
    #[serde(rename = "swapKind")]
    swap_kind: u8,
    #[serde(rename = "amountRaw")]
    amount_raw: String,
    #[serde(rename = "outputRaw")]
    output_raw: String,
    #[serde(rename = "tokenIn")]
    token_in: String,
    #[serde(rename = "tokenOut")]
    token_out: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawAdd {
    kind: String,
    #[serde(rename = "inputAmountsRaw")]
    input_amounts_raw: Vec<String>,
    #[serde(rename = "bptOutRaw")]
    bpt_out_raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawRemove {
    kind: String,
    #[serde(rename = "amountsOutRaw")]
    amounts_out_raw: Vec<String>,
    #[serde(rename = "bptInRaw")]
    bpt_in_raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawPool {
    #[serde(rename = "poolType")]
    pub pool_type: String,
    #[serde(rename = "chainId")]
    pub chain_id: String,
    #[serde(rename = "blockNumber")]
    pub block_number: String,
    #[serde(rename = "poolAddress")]
    pub pool_address: String,
    pub tokens: Vec<String>,
    #[serde(rename = "scalingFactors", default = "default_scaling_factors")]
    pub scaling_factors: Vec<String>,
    #[serde(rename = "swapFee", default = "default_swap_fee")]
    pub swap_fee: String,
    #[serde(rename = "balancesLiveScaled18", default = "default_balances")]
    pub balances_live_scaled_18: Vec<String>,
    #[serde(rename = "tokenRates", default = "default_token_rates")]
    pub token_rates: Vec<String>,
    #[serde(rename = "totalSupply", default = "default_total_supply")]
    pub total_supply: String,
    #[serde(rename = "aggregateSwapFee")]
    pub aggregate_swap_fee: Option<String>,
    #[serde(rename = "supportsUnbalancedLiquidity")]
    pub supports_unbalanced_liquidity: Option<bool>,
    // Weighted pool specific fields
    pub weights: Option<Vec<String>>,
    #[serde(rename = "poolVersion")]
    pub pool_version: Option<u32>,
    #[serde(rename = "minTokenBalances")]
    pub min_token_balances: Option<Vec<String>>,
    // Stable pool specific fields
    pub amp: Option<String>,
    // Gyro ECLP specific fields
    #[serde(rename = "paramsAlpha")]
    pub params_alpha: Option<String>,
    #[serde(rename = "paramsBeta")]
    pub params_beta: Option<String>,
    #[serde(rename = "paramsC")]
    pub params_c: Option<String>,
    #[serde(rename = "paramsS")]
    pub params_s: Option<String>,
    #[serde(rename = "paramsLambda")]
    pub params_lambda: Option<String>,
    #[serde(rename = "tauAlphaX")]
    pub tau_alpha_x: Option<String>,
    #[serde(rename = "tauAlphaY")]
    pub tau_alpha_y: Option<String>,
    #[serde(rename = "tauBetaX")]
    pub tau_beta_x: Option<String>,
    #[serde(rename = "tauBetaY")]
    pub tau_beta_y: Option<String>,
    pub u: Option<String>,
    pub v: Option<String>,
    pub w: Option<String>,
    pub z: Option<String>,
    #[serde(rename = "dSq")]
    pub d_sq: Option<String>,
    // Buffer specific fields
    pub rate: Option<String>,
    #[serde(rename = "maxDeposit")]
    pub max_deposit: Option<String>,
    #[serde(rename = "maxMint")]
    pub max_mint: Option<String>,
}

// Default functions for serde
fn default_scaling_factors() -> Vec<String> {
    vec!["1".to_string(), "1".to_string()]
}

fn default_swap_fee() -> String {
    "0".to_string()
}

fn default_balances() -> Vec<String> {
    vec!["0".to_string(), "0".to_string()]
}

fn default_token_rates() -> Vec<String> {
    vec![
        "1000000000000000000".to_string(),
        "1000000000000000000".to_string(),
    ]
}

fn default_total_supply() -> String {
    "0".to_string()
}

/// Read test data from JSON files in the testData directory
pub fn read_test_data() -> Result<TestData, Box<dyn std::error::Error>> {
    let mut pools: HashMap<String, SupportedPool> = HashMap::new();
    let mut swaps: Vec<Swap> = Vec::new();
    let mut adds: Vec<Add> = Vec::new();
    let mut removes: Vec<Remove> = Vec::new();

    // Resolve the directory path relative to the current file's directory
    let absolute_directory_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("testData")
        .join("testData");

    // Read all files in the directory
    let entries = fs::read_dir(absolute_directory_path)?;

    // Iterate over each file
    for entry in entries {
        let entry = entry?;
        let file_path = entry.path();
        // Check if the file ends with .json
        if let Some(extension) = file_path.extension() {
            if extension == "json" {
                let filename = file_path.file_name().unwrap().to_string_lossy().to_string();
                // Read the file content
                let file_content = fs::read_to_string(&file_path)?;
                // Parse the JSON content
                match serde_json::from_str::<RawTestFile>(&file_content) {
                    Ok(json_data) => {
                        // Process swaps
                        if let Some(raw_swaps) = json_data.swaps {
                            for raw_swap in raw_swaps {
                                swaps.push(Swap {
                                    swap_kind: raw_swap.swap_kind,
                                    amount_raw: raw_swap.amount_raw.parse()?,
                                    output_raw: raw_swap.output_raw.parse()?,
                                    token_in: raw_swap.token_in,
                                    token_out: raw_swap.token_out,
                                    test: filename.clone(),
                                });
                            }
                        }
                        // Process adds
                        if let Some(raw_adds) = json_data.adds {
                            for raw_add in raw_adds {
                                adds.push(Add {
                                    kind: if raw_add.kind == "Unbalanced" { 0 } else { 1 },
                                    input_amounts_raw: raw_add
                                        .input_amounts_raw
                                        .into_iter()
                                        .map(|a| a.parse())
                                        .collect::<Result<Vec<U256>, _>>()?,
                                    bpt_out_raw: raw_add.bpt_out_raw.parse()?,
                                    test: filename.clone(),
                                });
                            }
                        }
                        // Process removes
                        if let Some(raw_removes) = json_data.removes {
                            for raw_remove in raw_removes {
                                removes.push(Remove {
                                    kind: map_remove_kind(&raw_remove.kind),
                                    amounts_out_raw: raw_remove
                                        .amounts_out_raw
                                        .into_iter()
                                        .map(|a| a.parse())
                                        .collect::<Result<Vec<U256>, _>>()?,
                                    bpt_in_raw: raw_remove.bpt_in_raw.parse()?,
                                    test: filename.clone(),
                                });
                            }
                        }
                        // Process pool
                        let pool = map_pool(json_data.pool.clone())?;
                        pools.insert(filename.clone(), pool);
                    }
                    Err(e) => {
                        return Err(e.into());
                    }
                }
            }
        }
    }

    Ok(TestData {
        swaps,
        adds,
        removes,
        pools,
    })
}

/// Map remove liquidity kind string to enum value
fn map_remove_kind(kind: &str) -> u8 {
    match kind {
        "Proportional" => 0,
        "SingleTokenExactIn" => 1,
        "SingleTokenExactOut" => 2,
        _ => panic!("Unsupported RemoveKind: {}", kind),
    }
}

/// Map raw pool data to supported pool type
fn map_pool(raw_pool: RawPool) -> Result<SupportedPool, Box<dyn std::error::Error>> {
    match raw_pool.pool_type.as_str() {
        "WEIGHTED" => {
            let weights = match raw_pool.weights {
                Some(w) => w
                    .into_iter()
                    .map(|w_str| w_str.parse::<U256>())
                    .collect::<Result<Vec<U256>, _>>()?,
                None => {
                    return Err("Weighted pool missing weights".into());
                }
            };
            let weighted_state = WeightedState {
                base: BasePoolState {
                    pool_address: raw_pool.pool_address.clone(),
                    pool_type: raw_pool.pool_type.clone(),
                    tokens: raw_pool.tokens.clone(),
                    scaling_factors: raw_pool
                        .scaling_factors
                        .into_iter()
                        .map(|sf| sf.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    swap_fee: raw_pool.swap_fee.parse::<U256>()?,
                    balances_live_scaled_18: raw_pool
                        .balances_live_scaled_18
                        .into_iter()
                        .map(|b| b.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    token_rates: raw_pool
                        .token_rates
                        .into_iter()
                        .map(|r| r.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    total_supply: raw_pool.total_supply.parse::<U256>()?,
                    aggregate_swap_fee: raw_pool
                        .aggregate_swap_fee
                        .unwrap_or_else(|| "0".to_string())
                        .parse::<U256>()?,
                    supports_unbalanced_liquidity: raw_pool
                        .supports_unbalanced_liquidity
                        .unwrap_or(true),
                    hook_type: None,
                },
                weights,
                pool_version: raw_pool.pool_version,
                min_token_balances: raw_pool
                    .min_token_balances
                    .map(|balances| {
                        balances
                            .into_iter()
                            .map(|b| b.parse::<U256>())
                            .collect::<Result<Vec<U256>, _>>()
                    })
                    .transpose()?,
            };
            Ok(SupportedPool::Weighted(WeightedPool {
                base: PoolBase {
                    chain_id: raw_pool.chain_id.parse()?,
                    block_number: raw_pool.block_number.parse()?,
                    pool_address: raw_pool.pool_address,
                },
                state: weighted_state,
            }))
        }
        "STABLE" => {
            let amp = match raw_pool.amp {
                Some(a) => a.parse::<U256>()?,
                None => {
                    return Err("Stable pool missing amp".into());
                }
            };
            let stable_state = StableState {
                base: BasePoolState {
                    pool_address: raw_pool.pool_address.clone(),
                    pool_type: raw_pool.pool_type.clone(),
                    tokens: raw_pool.tokens.clone(),
                    scaling_factors: raw_pool
                        .scaling_factors
                        .into_iter()
                        .map(|sf| sf.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    swap_fee: raw_pool.swap_fee.parse::<U256>()?,
                    balances_live_scaled_18: raw_pool
                        .balances_live_scaled_18
                        .into_iter()
                        .map(|b| b.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    token_rates: raw_pool
                        .token_rates
                        .into_iter()
                        .map(|r| r.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    total_supply: raw_pool.total_supply.parse::<U256>()?,
                    aggregate_swap_fee: raw_pool
                        .aggregate_swap_fee
                        .unwrap_or_else(|| "0".to_string())
                        .parse::<U256>()?,
                    supports_unbalanced_liquidity: raw_pool
                        .supports_unbalanced_liquidity
                        .unwrap_or(true),
                    hook_type: None,
                },
                mutable: StableMutable { amp },
            };
            Ok(SupportedPool::Stable(StablePool {
                base: PoolBase {
                    chain_id: raw_pool.chain_id.parse()?,
                    block_number: raw_pool.block_number.parse()?,
                    pool_address: raw_pool.pool_address,
                },
                state: stable_state,
            }))
        }
        "GYROE" => {
            // Parse all Gyro ECLP parameters
            let alpha = raw_pool
                .params_alpha
                .as_ref()
                .ok_or("Gyro ECLP pool missing paramsAlpha")?
                .parse::<I256>()?;
            let beta = raw_pool
                .params_beta
                .as_ref()
                .ok_or("Gyro ECLP pool missing paramsBeta")?
                .parse::<I256>()?;
            let c = raw_pool
                .params_c
                .as_ref()
                .ok_or("Gyro ECLP pool missing paramsC")?
                .parse::<I256>()?;
            let s = raw_pool
                .params_s
                .as_ref()
                .ok_or("Gyro ECLP pool missing paramsS")?
                .parse::<I256>()?;
            let lambda = raw_pool
                .params_lambda
                .as_ref()
                .ok_or("Gyro ECLP pool missing paramsLambda")?
                .parse::<I256>()?;
            let tau_alpha_x = raw_pool
                .tau_alpha_x
                .as_ref()
                .ok_or("Gyro ECLP pool missing tauAlphaX")?
                .parse::<I256>()?;
            let tau_alpha_y = raw_pool
                .tau_alpha_y
                .as_ref()
                .ok_or("Gyro ECLP pool missing tauAlphaY")?
                .parse::<I256>()?;
            let tau_beta_x = raw_pool
                .tau_beta_x
                .as_ref()
                .ok_or("Gyro ECLP pool missing tauBetaX")?
                .parse::<I256>()?;
            let tau_beta_y = raw_pool
                .tau_beta_y
                .as_ref()
                .ok_or("Gyro ECLP pool missing tauBetaY")?
                .parse::<I256>()?;
            let u = raw_pool
                .u
                .as_ref()
                .ok_or("Gyro ECLP pool missing u")?
                .parse::<I256>()?;
            let v = raw_pool
                .v
                .as_ref()
                .ok_or("Gyro ECLP pool missing v")?
                .parse::<I256>()?;
            let w = raw_pool
                .w
                .as_ref()
                .ok_or("Gyro ECLP pool missing w")?
                .parse::<I256>()?;
            let z = raw_pool
                .z
                .as_ref()
                .ok_or("Gyro ECLP pool missing z")?
                .parse::<I256>()?;
            let d_sq = raw_pool
                .d_sq
                .as_ref()
                .ok_or("Gyro ECLP pool missing dSq")?
                .parse::<I256>()?;

            let gyro_eclp_state = GyroECLPState {
                base: BasePoolState {
                    pool_address: raw_pool.pool_address.clone(),
                    pool_type: raw_pool.pool_type.clone(),
                    tokens: raw_pool.tokens.clone(),
                    scaling_factors: raw_pool
                        .scaling_factors
                        .into_iter()
                        .map(|sf| sf.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    swap_fee: raw_pool.swap_fee.parse::<U256>()?,
                    balances_live_scaled_18: raw_pool
                        .balances_live_scaled_18
                        .into_iter()
                        .map(|b| b.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    token_rates: raw_pool
                        .token_rates
                        .into_iter()
                        .map(|r| r.parse::<U256>())
                        .collect::<Result<Vec<U256>, _>>()?,
                    total_supply: raw_pool.total_supply.parse::<U256>()?,
                    aggregate_swap_fee: raw_pool
                        .aggregate_swap_fee
                        .unwrap_or_else(|| "0".to_string())
                        .parse::<U256>()?,
                    supports_unbalanced_liquidity: raw_pool
                        .supports_unbalanced_liquidity
                        .unwrap_or(true),
                    hook_type: None,
                },
                immutable: GyroECLPImmutable {
                    alpha,
                    beta,
                    c,
                    s,
                    lambda,
                    tau_alpha_x,
                    tau_alpha_y,
                    tau_beta_x,
                    tau_beta_y,
                    u,
                    v,
                    w,
                    z,
                    d_sq,
                },
            };
            Ok(SupportedPool::GyroECLP(GyroECLPPool {
                base: PoolBase {
                    chain_id: raw_pool.chain_id.parse()?,
                    block_number: raw_pool.block_number.parse()?,
                    pool_address: raw_pool.pool_address,
                },
                state: gyro_eclp_state,
            }))
        }
        "Buffer" => {
            // Parse Buffer parameters
            let rate = raw_pool
                .rate
                .as_ref()
                .ok_or("Buffer pool missing rate")?
                .parse::<U256>()?;

            let max_deposit = raw_pool
                .max_deposit
                .as_ref()
                .map(|d| d.parse::<U256>())
                .transpose()?;

            let max_mint = raw_pool
                .max_mint
                .as_ref()
                .map(|m| m.parse::<U256>())
                .transpose()?;

            // Buffer pools have minimal required fields, use defaults for missing ones
            let buffer_state = BufferState {
                base: BasePoolState {
                    pool_address: raw_pool.pool_address.clone(),
                    pool_type: raw_pool.pool_type.clone(),
                    tokens: raw_pool.tokens.clone(),
                    scaling_factors: vec![U256::ONE, U256::ONE],
                    swap_fee: U256::from(0u64),
                    balances_live_scaled_18: vec![U256::from(0u64), U256::from(0u64)],
                    token_rates: vec![
                        U256::from(1000000000000000000u64),
                        U256::from(1000000000000000000u64),
                    ],
                    total_supply: U256::from(0u64),
                    aggregate_swap_fee: U256::from(0u64),
                    supports_unbalanced_liquidity: true,
                    hook_type: None,
                },
                mutable: BufferMutable {
                    rate,
                    max_deposit,
                    max_mint,
                },
                immutable: BufferImmutable {
                    pool_address: raw_pool.pool_address.clone(),
                    tokens: raw_pool.tokens.clone(),
                },
            };
            Ok(SupportedPool::Buffer(BufferPool {
                base: PoolBase {
                    chain_id: raw_pool.chain_id.parse()?,
                    block_number: raw_pool.block_number.parse()?,
                    pool_address: raw_pool.pool_address,
                },
                state: buffer_state,
            }))
        }
        _ => Err(format!("Unsupported pool type: {}", raw_pool.pool_type).into()),
    }
}

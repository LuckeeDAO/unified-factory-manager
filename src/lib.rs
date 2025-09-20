//! Unified Factory Manager Contract
//!
//! 统一工厂管理器：管理所有工厂合约并创建完整的决策系统
//!
//! 核心功能：
//! - 管理决策NFT工厂、奖品NFT工厂、主控合约工厂
//! - 创建完整的决策系统（NFT合约 + 奖品合约 + 主控合约）
//! - 提供统一的系统管理和监控接口
//! - 协调各个工厂合约的交互
//!
//! 系统架构：
//! - 决策NFT工厂：创建参与者NFT合约
//! - 奖品NFT工厂：创建奖品NFT合约
//! - 主控合约工厂：创建主控合约
//! - 统一管理器：协调整个系统

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, 
    Response, StdResult, Addr, StdError, Timestamp, Uint128, WasmMsg, CosmosMsg,
    QueryRequest, WasmQuery
};
use cosmwasm_schema::cw_serde;
use cw_storage_plus::{Item, Map};
use cw2::set_contract_version;

// 使用共享接口
use shared_interfaces::{
    AlgorithmType, DistributionStrategy, VotingReward,
    NftInstantiateMsg, NftExecuteMsg, NftQueryMsg,
    VotingStatus, CommitmentInfo, RevealInfo
};

// 使用奖品类型
use reward_types::{
    RewardAttribute, RewardMetadata, LotterySessionInfo, RewardStats,
    RewardMintInfo, MultiRewardInfo, DistributionStrategy as RewardDistributionStrategy
};

// 版本信息
const CONTRACT_NAME: &str = "unified-factory-manager";
const CONTRACT_VERSION: &str = "0.1.0";

// ==================== 消息定义 ====================

#[cw_serde]
/// 统一工厂管理器实例化消息
pub struct InstantiateMsg {
    pub admin: String,
    pub decision_nft_factory: String,
    pub reward_nft_factory: String,
    pub main_controller_factory: String,
    pub fee_amount: Option<Uint128>,
    pub max_systems_per_creator: Option<u32>,
    pub supported_networks: Vec<String>,
}

#[cw_serde]
/// 统一工厂管理器执行消息
pub enum ExecuteMsg {
    // 创建完整的决策系统
    CreateDecisionSystem {
        algorithm_type: AlgorithmType,
        system_config: DecisionSystemConfig,
        participants: Vec<String>,
        metadata: SystemMetadata,
    },
    
    // 管理决策系统
    PauseSystem { system_id: String },
    ResumeSystem { system_id: String },
    DestroySystem { system_id: String },
    
    // 更新系统配置
    UpdateSystemConfig {
        system_id: String,
        config: DecisionSystemConfig,
    },
    
    // 更新工厂地址
    UpdateFactoryAddresses {
        decision_nft_factory: Option<String>,
        reward_nft_factory: Option<String>,
        main_controller_factory: Option<String>,
    },
    
    // 更新管理器配置
    UpdateManagerConfig {
        fee_amount: Option<Uint128>,
        max_systems_per_creator: Option<u32>,
        supported_networks: Option<Vec<String>>,
    },
}

#[cw_serde]
/// 统一工厂管理器查询消息
pub enum QueryMsg {
    // 查询决策系统信息
    GetSystemInfo { system_id: String },
    GetSystemByType { algorithm_type: AlgorithmType },
    
    // 查询系统统计信息
    GetSystemStats {},
    GetSystemsByCreator { creator: String },
    
    // 查询系统列表
    ListSystems {
        start_after: Option<String>,
        limit: Option<u32>,
        algorithm_type: Option<AlgorithmType>,
    },
    
    // 查询工厂状态
    GetFactoryStatus {},
    GetFactoryAddresses {},
    
    // 查询管理器配置
    GetManagerConfig {},
}

// ==================== 数据结构 ====================

#[cw_serde]
/// 决策系统配置
pub struct DecisionSystemConfig {
    pub nft_config: NftSystemConfig,
    pub reward_config: RewardSystemConfig,
    pub controller_config: ControllerSystemConfig,
}

#[cw_serde]
/// NFT系统配置
pub struct NftSystemConfig {
    pub name: String,
    pub symbol: String,
    pub minter: String,
    pub max_participants: u32,
    pub session_active: bool,
    pub transfers_locked: bool,
}

#[cw_serde]
/// 奖品系统配置
pub struct RewardSystemConfig {
    pub name: String,
    pub symbol: String,
    pub minter: String,
    pub max_rewards: u32,
    pub reward_type: RewardType,
    pub reward_metadata: VotingReward,
}

#[cw_serde]
/// 主控系统配置
pub struct ControllerSystemConfig {
    pub admin: String,
    pub min_participants: u32,
    pub max_participants: u32,
    pub default_time_control: TimeControlMode,
    pub fee_amount: Option<Uint128>,
}

#[cw_serde]
/// 奖品类型
pub enum RewardType {
    SingleReward,
    MultiReward,
    HierarchicalReward,
    CompensationReward,
    PokerReward,
}

#[cw_serde]
/// 时间控制模式
pub enum TimeControlMode {
    BlockHeight {
        commitment_height: u64,
        reveal_height: u64,
    },
    TimeInterval {
        commitment_duration: u64,
        reveal_duration: u64,
    },
}

#[cw_serde]
/// 决策系统实例
pub struct DecisionSystemInstance {
    pub system_id: String,
    pub algorithm_type: AlgorithmType,
    pub creator: String,
    pub created_at: Timestamp,
    pub status: SystemStatus,
    pub config: DecisionSystemConfig,
    pub metadata: SystemMetadata,
    pub nft_contract: String,
    pub reward_contract: String,
    pub controller_contract: String,
}

#[cw_serde]
/// 系统状态
pub enum SystemStatus {
    Active,
    Paused,
    Destroyed,
}

#[cw_serde]
/// 系统元数据
pub struct SystemMetadata {
    pub name: String,
    pub description: String,
    pub image_uri: Option<String>,
    pub external_link: Option<String>,
    pub tags: Vec<String>,
}

#[cw_serde]
/// 管理器配置
pub struct ManagerConfig {
    pub admin: Addr,
    pub decision_nft_factory: Addr,
    pub reward_nft_factory: Addr,
    pub main_controller_factory: Addr,
    pub fee_amount: Option<Uint128>,
    pub max_systems_per_creator: Option<u32>,
    pub supported_networks: Vec<String>,
}

#[cw_serde]
/// 系统统计信息
pub struct SystemStats {
    pub total_systems: u64,
    pub active_systems: u64,
    pub paused_systems: u64,
    pub destroyed_systems: u64,
    pub systems_by_type: std::collections::HashMap<String, u64>,
    pub total_creators: u64,
}

#[cw_serde]
/// 工厂状态
pub struct FactoryStatus {
    pub decision_nft_factory: FactoryInfo,
    pub reward_nft_factory: FactoryInfo,
    pub main_controller_factory: FactoryInfo,
}

#[cw_serde]
/// 工厂信息
pub struct FactoryInfo {
    pub address: String,
    pub status: String,
    pub total_contracts: u64,
    pub active_contracts: u64,
}

// ==================== 存储定义 ====================

const MANAGER_CONFIG: Item<ManagerConfig> = Item::new("manager_config");
const DECISION_SYSTEMS: Map<String, DecisionSystemInstance> = Map::new("decision_systems");
const CREATOR_SYSTEMS: Map<String, Vec<String>> = Map::new("creator_systems");
const SYSTEM_INDEX: Map<u64, String> = Map::new("system_index");

// ==================== 入口点 ====================

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    let config = ManagerConfig {
        admin: deps.api.addr_validate(&msg.admin)?,
        decision_nft_factory: deps.api.addr_validate(&msg.decision_nft_factory)?,
        reward_nft_factory: deps.api.addr_validate(&msg.reward_nft_factory)?,
        main_controller_factory: deps.api.addr_validate(&msg.main_controller_factory)?,
        fee_amount: msg.fee_amount,
        max_systems_per_creator: msg.max_systems_per_creator,
        supported_networks: msg.supported_networks,
    };

    MANAGER_CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute("decision_nft_factory", msg.decision_nft_factory)
        .add_attribute("reward_nft_factory", msg.reward_nft_factory)
        .add_attribute("main_controller_factory", msg.main_controller_factory))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::CreateDecisionSystem {
            algorithm_type,
            system_config,
            participants,
            metadata,
        } => execute_create_decision_system(deps, env, info, algorithm_type, system_config, participants, metadata),
        ExecuteMsg::PauseSystem { system_id } => execute_pause_system(deps, info, system_id),
        ExecuteMsg::ResumeSystem { system_id } => execute_resume_system(deps, info, system_id),
        ExecuteMsg::DestroySystem { system_id } => execute_destroy_system(deps, info, system_id),
        ExecuteMsg::UpdateSystemConfig { system_id, config } => {
            execute_update_system_config(deps, info, system_id, config)
        }
        ExecuteMsg::UpdateFactoryAddresses {
            decision_nft_factory,
            reward_nft_factory,
            main_controller_factory,
        } => execute_update_factory_addresses(deps, info, decision_nft_factory, reward_nft_factory, main_controller_factory),
        ExecuteMsg::UpdateManagerConfig {
            fee_amount,
            max_systems_per_creator,
            supported_networks,
        } => execute_update_manager_config(deps, info, fee_amount, max_systems_per_creator, supported_networks),
    }
}

#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetSystemInfo { system_id } => {
            let system = DECISION_SYSTEMS.load(deps.storage, system_id)?;
            to_json_binary(&system)
        }
        QueryMsg::GetSystemByType { algorithm_type } => {
            let systems = query_systems_by_type(deps, algorithm_type)?;
            to_json_binary(&systems)
        }
        QueryMsg::GetSystemStats {} => {
            let stats = query_system_stats(deps)?;
            to_json_binary(&stats)
        }
        QueryMsg::GetSystemsByCreator { creator } => {
            let systems = CREATOR_SYSTEMS.load(deps.storage, creator).unwrap_or_default();
            to_json_binary(&systems)
        }
        QueryMsg::ListSystems {
            start_after,
            limit,
            algorithm_type,
        } => {
            let systems = query_list_systems(deps, start_after, limit, algorithm_type)?;
            to_json_binary(&systems)
        }
        QueryMsg::GetFactoryStatus {} => {
            let status = query_factory_status(deps, env)?;
            to_json_binary(&status)
        }
        QueryMsg::GetFactoryAddresses {} => {
            let config = MANAGER_CONFIG.load(deps.storage)?;
            to_json_binary(&config)
        }
        QueryMsg::GetManagerConfig {} => {
            let config = MANAGER_CONFIG.load(deps.storage)?;
            to_json_binary(&config)
        }
    }
}

// ==================== 执行函数 ====================

fn execute_create_decision_system(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    algorithm_type: AlgorithmType,
    system_config: DecisionSystemConfig,
    participants: Vec<String>,
    metadata: SystemMetadata,
) -> StdResult<Response> {
    // 验证管理员权限
    let manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can create systems"));
    }

    // 验证参与者数量
    if participants.len() > system_config.nft_config.max_participants as usize {
        return Err(StdError::generic_err("Too many participants"));
    }

    if participants.len() < system_config.controller_config.min_participants as usize {
        return Err(StdError::generic_err("Not enough participants"));
    }

    // 生成系统ID
    let system_id = format!("system_{}_{}", algorithm_type.as_str(), env.block.time.seconds());

    // 创建NFT合约
    let nft_contract_msg = WasmMsg::Execute {
        contract_addr: manager_config.decision_nft_factory.to_string(),
        msg: to_json_binary(&decision_nft_factory::ExecuteMsg::CreateNftContract {
            algorithm_type: algorithm_type.clone(),
            config: decision_nft_factory::NftContractConfig {
                name: system_config.nft_config.name.clone(),
                symbol: system_config.nft_config.symbol.clone(),
                minter: system_config.nft_config.minter.clone(),
                max_participants: system_config.nft_config.max_participants,
                session_active: system_config.nft_config.session_active,
                transfers_locked: system_config.nft_config.transfers_locked,
                algorithm_specific_config: decision_nft_factory::AlgorithmSpecificConfig::SingleTargetLottery {
                    random_seed: None,
                    winner_selection: decision_nft_factory::WinnerSelectionMethod::Random,
                },
            },
            participants: participants.clone(),
            metadata: decision_nft_factory::ContractMetadata {
                name: metadata.name.clone(),
                description: metadata.description.clone(),
                image_uri: metadata.image_uri.clone(),
                external_link: metadata.external_link.clone(),
                tags: metadata.tags.clone(),
            },
        })?,
        funds: vec![],
    };

    // 创建奖品NFT合约
    let reward_contract_msg = WasmMsg::Execute {
        contract_addr: manager_config.reward_nft_factory.to_string(),
        msg: to_json_binary(&reward_nft_factory::ExecuteMsg::CreateRewardNftContract {
            reward_type: reward_nft_factory::RewardType::SingleReward,
            config: reward_nft_factory::RewardNftConfig {
                name: system_config.reward_config.name.clone(),
                symbol: system_config.reward_config.symbol.clone(),
                minter: system_config.reward_config.minter.clone(),
                max_rewards: system_config.reward_config.max_rewards,
                reward_specific_config: reward_nft_factory::RewardSpecificConfig::SingleReward {
                    reward_metadata: system_config.reward_config.reward_metadata.clone(),
                    auto_mint: true,
                },
            },
            session_info: LotterySessionInfo {
                session_id: system_id.clone(),
                title: metadata.name.clone(),
                description: metadata.description.clone(),
                creator: info.sender.to_string(),
                created_at: env.block.time,
                total_rewards: 1,
                minted_rewards: 0,
            },
            metadata: reward_nft_factory::RewardContractMetadata {
                name: format!("{} Rewards", metadata.name),
                description: format!("Rewards for {}", metadata.description),
                image_uri: metadata.image_uri.clone(),
                external_link: metadata.external_link.clone(),
                tags: metadata.tags.clone(),
                session_id: system_id.clone(),
            },
        })?,
        funds: vec![],
    };

    // 创建主控合约
    let controller_contract_msg = WasmMsg::Execute {
        contract_addr: manager_config.main_controller_factory.to_string(),
        msg: to_json_binary(&main_controller_factory::ExecuteMsg::CreateControllerContract {
            algorithm_type: algorithm_type.clone(),
            config: main_controller_factory::ControllerConfig {
                admin: system_config.controller_config.admin.clone(),
                min_participants: system_config.controller_config.min_participants,
                max_participants: system_config.controller_config.max_participants,
                default_time_control: main_controller_factory::TimeControlMode::BlockHeight {
                    commitment_height: 100,
                    reveal_height: 50,
                },
                fee_amount: system_config.controller_config.fee_amount,
                reward_nft_contract: None,
                algorithm_specific_config: main_controller_factory::AlgorithmSpecificConfig::SingleTargetLottery {
                    random_seed: None,
                    winner_selection: main_controller_factory::WinnerSelectionMethod::Random,
                },
            },
            nft_contract: "nft_contract".to_string(), // 将在实际部署时替换
            reward_contract: "reward_contract".to_string(), // 将在实际部署时替换
            metadata: main_controller_factory::ControllerMetadata {
                name: format!("{} Controller", metadata.name),
                description: format!("Controller for {}", metadata.description),
                image_uri: metadata.image_uri.clone(),
                external_link: metadata.external_link.clone(),
                tags: metadata.tags.clone(),
            },
        })?,
        funds: vec![],
    };

    // 保存系统实例
    let system_instance = DecisionSystemInstance {
        system_id: system_id.clone(),
        algorithm_type: algorithm_type.clone(),
        creator: info.sender.to_string(),
        created_at: env.block.time,
        status: SystemStatus::Active,
        config: system_config,
        metadata,
        nft_contract: "nft_contract".to_string(), // 将在实际部署时替换
        reward_contract: "reward_contract".to_string(), // 将在实际部署时替换
        controller_contract: "controller_contract".to_string(), // 将在实际部署时替换
    };

    DECISION_SYSTEMS.save(deps.storage, &system_id, &system_instance)?;

    // 更新创建者系统列表
    let mut creator_systems = CREATOR_SYSTEMS.load(deps.storage, info.sender.to_string()).unwrap_or_default();
    creator_systems.push(system_id.clone());
    CREATOR_SYSTEMS.save(deps.storage, info.sender.to_string(), &creator_systems)?;

    Ok(Response::new()
        .add_message(nft_contract_msg)
        .add_message(reward_contract_msg)
        .add_message(controller_contract_msg)
        .add_attribute("method", "create_decision_system")
        .add_attribute("system_id", system_id)
        .add_attribute("algorithm_type", algorithm_type.as_str())
        .add_attribute("participants_count", participants.len().to_string()))
}

fn execute_pause_system(
    deps: DepsMut,
    info: MessageInfo,
    system_id: String,
) -> StdResult<Response> {
    // 验证管理员权限
    let manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can pause systems"));
    }

    let mut system = DECISION_SYSTEMS.load(deps.storage, &system_id)?;
    system.status = SystemStatus::Paused;
    DECISION_SYSTEMS.save(deps.storage, &system_id, &system)?;

    Ok(Response::new()
        .add_attribute("method", "pause_system")
        .add_attribute("system_id", system_id))
}

fn execute_resume_system(
    deps: DepsMut,
    info: MessageInfo,
    system_id: String,
) -> StdResult<Response> {
    // 验证管理员权限
    let manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can resume systems"));
    }

    let mut system = DECISION_SYSTEMS.load(deps.storage, &system_id)?;
    system.status = SystemStatus::Active;
    DECISION_SYSTEMS.save(deps.storage, &system_id, &system)?;

    Ok(Response::new()
        .add_attribute("method", "resume_system")
        .add_attribute("system_id", system_id))
}

fn execute_destroy_system(
    deps: DepsMut,
    info: MessageInfo,
    system_id: String,
) -> StdResult<Response> {
    // 验证管理员权限
    let manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can destroy systems"));
    }

    let mut system = DECISION_SYSTEMS.load(deps.storage, &system_id)?;
    system.status = SystemStatus::Destroyed;
    DECISION_SYSTEMS.save(deps.storage, &system_id, &system)?;

    Ok(Response::new()
        .add_attribute("method", "destroy_system")
        .add_attribute("system_id", system_id))
}

fn execute_update_system_config(
    deps: DepsMut,
    info: MessageInfo,
    system_id: String,
    config: DecisionSystemConfig,
) -> StdResult<Response> {
    // 验证管理员权限
    let manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can update system config"));
    }

    let mut system = DECISION_SYSTEMS.load(deps.storage, &system_id)?;
    system.config = config;
    DECISION_SYSTEMS.save(deps.storage, &system_id, &system)?;

    Ok(Response::new()
        .add_attribute("method", "update_system_config")
        .add_attribute("system_id", system_id))
}

fn execute_update_factory_addresses(
    deps: DepsMut,
    info: MessageInfo,
    decision_nft_factory: Option<String>,
    reward_nft_factory: Option<String>,
    main_controller_factory: Option<String>,
) -> StdResult<Response> {
    // 验证管理员权限
    let mut manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can update factory addresses"));
    }

    if let Some(addr) = decision_nft_factory {
        manager_config.decision_nft_factory = deps.api.addr_validate(&addr)?;
    }
    if let Some(addr) = reward_nft_factory {
        manager_config.reward_nft_factory = deps.api.addr_validate(&addr)?;
    }
    if let Some(addr) = main_controller_factory {
        manager_config.main_controller_factory = deps.api.addr_validate(&addr)?;
    }

    MANAGER_CONFIG.save(deps.storage, &manager_config)?;

    Ok(Response::new()
        .add_attribute("method", "update_factory_addresses"))
}

fn execute_update_manager_config(
    deps: DepsMut,
    info: MessageInfo,
    fee_amount: Option<Uint128>,
    max_systems_per_creator: Option<u32>,
    supported_networks: Option<Vec<String>>,
) -> StdResult<Response> {
    // 验证管理员权限
    let mut manager_config = MANAGER_CONFIG.load(deps.storage)?;
    if info.sender != manager_config.admin {
        return Err(StdError::generic_err("Only admin can update manager config"));
    }

    if let Some(fee) = fee_amount {
        manager_config.fee_amount = Some(fee);
    }
    if let Some(max_systems) = max_systems_per_creator {
        manager_config.max_systems_per_creator = Some(max_systems);
    }
    if let Some(networks) = supported_networks {
        manager_config.supported_networks = networks;
    }

    MANAGER_CONFIG.save(deps.storage, &manager_config)?;

    Ok(Response::new()
        .add_attribute("method", "update_manager_config"))
}

// ==================== 查询函数 ====================

fn query_systems_by_type(
    deps: Deps,
    algorithm_type: AlgorithmType,
) -> StdResult<Vec<DecisionSystemInstance>> {
    let systems: StdResult<Vec<DecisionSystemInstance>> = DECISION_SYSTEMS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .filter(|item| {
            if let Ok((_, system)) = item {
                system.algorithm_type == algorithm_type && system.status == SystemStatus::Active
            } else {
                false
            }
        })
        .map(|item| item.map(|(_, system)| system))
        .collect();

    Ok(systems?)
}

fn query_system_stats(deps: Deps) -> StdResult<SystemStats> {
    let mut total_systems = 0u64;
    let mut active_systems = 0u64;
    let mut paused_systems = 0u64;
    let mut destroyed_systems = 0u64;
    let mut systems_by_type = std::collections::HashMap::new();
    let mut creators = std::collections::HashSet::new();

    for item in DECISION_SYSTEMS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let (_, system) = item?;
        total_systems += 1;
        creators.insert(system.creator.clone());

        match system.status {
            SystemStatus::Active => active_systems += 1,
            SystemStatus::Paused => paused_systems += 1,
            SystemStatus::Destroyed => destroyed_systems += 1,
        }

        let type_name = system.algorithm_type.as_str().to_string();
        *systems_by_type.entry(type_name).or_insert(0) += 1;
    }

    Ok(SystemStats {
        total_systems,
        active_systems,
        paused_systems,
        destroyed_systems,
        systems_by_type,
        total_creators: creators.len() as u64,
    })
}

fn query_list_systems(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
    algorithm_type: Option<AlgorithmType>,
) -> StdResult<Vec<DecisionSystemInstance>> {
    let limit = limit.unwrap_or(30).min(100) as usize;
    let mut systems = Vec::new();

    for item in DECISION_SYSTEMS.range(deps.storage, start_after, None, cosmwasm_std::Order::Ascending) {
        let (_, system) = item?;
        
        if let Some(filter_type) = &algorithm_type {
            if system.algorithm_type != *filter_type {
                continue;
            }
        }

        systems.push(system);
        if systems.len() >= limit {
            break;
        }
    }

    Ok(systems)
}

fn query_factory_status(deps: Deps, env: Env) -> StdResult<FactoryStatus> {
    let config = MANAGER_CONFIG.load(deps.storage)?;
    
    // 查询决策NFT工厂状态
    let decision_nft_factory_status = query_factory_info(deps, &config.decision_nft_factory)?;
    
    // 查询奖品NFT工厂状态
    let reward_nft_factory_status = query_factory_info(deps, &config.reward_nft_factory)?;
    
    // 查询主控合约工厂状态
    let main_controller_factory_status = query_factory_info(deps, &config.main_controller_factory)?;

    Ok(FactoryStatus {
        decision_nft_factory: decision_nft_factory_status,
        reward_nft_factory: reward_nft_factory_status,
        main_controller_factory: main_controller_factory_status,
    })
}

fn query_factory_info(deps: Deps, factory_addr: &Addr) -> StdResult<FactoryInfo> {
    // 查询工厂统计信息
    let stats_query = WasmQuery::Smart {
        contract_addr: factory_addr.to_string(),
        msg: to_json_binary(&decision_nft_factory::QueryMsg::GetFactoryStats {})?,
    };
    
    let stats: decision_nft_factory::FactoryStats = deps.querier.query(&QueryRequest::Wasm(stats_query))?;

    Ok(FactoryInfo {
        address: factory_addr.to_string(),
        status: "Active".to_string(),
        total_contracts: stats.total_contracts,
        active_contracts: stats.active_contracts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::{coins, from_json};

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("creator", &coins(1000, "token"));

        let msg = InstantiateMsg {
            admin: "creator".to_string(),
            decision_nft_factory: "decision_nft_factory".to_string(),
            reward_nft_factory: "reward_nft_factory".to_string(),
            main_controller_factory: "main_controller_factory".to_string(),
            fee_amount: Some(Uint128::new(1000)),
            max_systems_per_creator: Some(10),
            supported_networks: vec!["neutron-1".to_string()],
        };

        let res = instantiate(deps.as_mut(), env, info, msg).unwrap();
        assert_eq!(res.attributes.len(), 4);
    }

    #[test]
    fn test_create_decision_system() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("admin", &[]);

        // 先实例化
        let instantiate_msg = InstantiateMsg {
            admin: "admin".to_string(),
            decision_nft_factory: "decision_nft_factory".to_string(),
            reward_nft_factory: "reward_nft_factory".to_string(),
            main_controller_factory: "main_controller_factory".to_string(),
            fee_amount: None,
            max_systems_per_creator: None,
            supported_networks: vec![],
        };
        instantiate(deps.as_mut(), env.clone(), mock_info("admin", &[]), instantiate_msg).unwrap();

        // 创建决策系统
        let create_msg = ExecuteMsg::CreateDecisionSystem {
            algorithm_type: AlgorithmType::SingleTargetLottery,
            system_config: DecisionSystemConfig {
                nft_config: NftSystemConfig {
                    name: "Test NFT".to_string(),
                    symbol: "TEST".to_string(),
                    minter: "admin".to_string(),
                    max_participants: 100,
                    session_active: true,
                    transfers_locked: true,
                },
                reward_config: RewardSystemConfig {
                    name: "Test Reward".to_string(),
                    symbol: "REWARD".to_string(),
                    minter: "admin".to_string(),
                    max_rewards: 10,
                    reward_type: RewardType::SingleReward,
                    reward_metadata: VotingReward {
                        name: "Winner NFT".to_string(),
                        description: "A special NFT for the winner".to_string(),
                        image_uri: None,
                        external_link: None,
                        attributes: None,
                        background_color: None,
                        animation_url: None,
                        youtube_url: None,
                    },
                },
                controller_config: ControllerSystemConfig {
                    admin: "admin".to_string(),
                    min_participants: 2,
                    max_participants: 100,
                    default_time_control: TimeControlMode::BlockHeight {
                        commitment_height: 100,
                        reveal_height: 50,
                    },
                    fee_amount: Some(Uint128::new(1000)),
                },
            },
            participants: vec!["participant1".to_string(), "participant2".to_string()],
            metadata: SystemMetadata {
                name: "Test System".to_string(),
                description: "Test system description".to_string(),
                image_uri: None,
                external_link: None,
                tags: vec!["test".to_string()],
            },
        };

        let res = execute(deps.as_mut(), env, info, create_msg).unwrap();
        assert_eq!(res.attributes[0].value, "create_decision_system");
    }

    #[test]
    fn test_get_system_stats() {
        let mut deps = mock_dependencies();
        let env = mock_env();

        // 实例化
        let instantiate_msg = InstantiateMsg {
            admin: "admin".to_string(),
            decision_nft_factory: "decision_nft_factory".to_string(),
            reward_nft_factory: "reward_nft_factory".to_string(),
            main_controller_factory: "main_controller_factory".to_string(),
            fee_amount: None,
            max_systems_per_creator: None,
            supported_networks: vec![],
        };
        instantiate(deps.as_mut(), env.clone(), mock_info("admin", &[]), instantiate_msg).unwrap();

        // 查询统计信息
        let msg = QueryMsg::GetSystemStats {};
        let res = query(deps.as_ref(), env, msg).unwrap();
        let stats: SystemStats = from_json(res).unwrap();
        
        assert_eq!(stats.total_systems, 0);
        assert_eq!(stats.active_systems, 0);
        assert_eq!(stats.total_creators, 0);
    }
}

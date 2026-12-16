///
/// The REVM adapter.
///
pub mod address_iterator;
pub mod input;
pub mod revm_type_conversions;

use std::collections::HashMap;
use std::convert::Infallible;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Instant;

use colored::Colorize;
use revm::{
    ExecuteCommitEvm, InspectCommitEvm,
    context::ContextTr,
    context::Evm,
    database::states::block_hash_cache::BlockHashCache,
    database::{CacheState, Database, states::plain_account::PlainStorage},
    handler::{EthFrame, EthPrecompiles, instructions::EthInstructions},
    inspector::inspectors::TracerEip3155,
    interpreter::interpreter::EthInterpreter,
    primitives::{Address, FixedBytes, U256},
    state::AccountInfo,
};

use crate::test::case::input::calldata::Calldata;

/// The overloaded REVM Context type.
type Context = revm::context::Context<
    revm::context::BlockEnv,
    revm::context::TxEnv,
    revm::context::CfgEnv,
    revm::database::State<revm::database::EmptyDB>,
    revm::context::Journal<revm::database::State<revm::database::EmptyDB>>,
    (),
    revm::context::LocalContext,
>;

///
/// REVM instance with its internal state.
///
#[derive(Debug)]
pub enum REVM {
    /// REVM without tracing.
    Default(Evm<Context, (), EthInstructions<EthInterpreter, Context>, EthPrecompiles, EthFrame>),
    /// REVM with EIP-3155 tracer.
    Tracing(
        Evm<
            Context,
            TracerEip3155,
            EthInstructions<EthInterpreter, Context>,
            EthPrecompiles,
            EthFrame,
        >,
    ),
}

impl REVM {
    ///
    /// The REVM hardfork matching the version cell's EVM version, or the
    /// newest hardfork when the cell is empty.
    ///
    pub fn spec_id() -> revm::primitives::hardfork::SpecId {
        use revm::primitives::hardfork::SpecId;
        match crate::version_cell::VersionCell::get().evm_version() {
            Some(solx_utils::EVMVersion::Istanbul) => SpecId::ISTANBUL,
            Some(solx_utils::EVMVersion::Berlin) => SpecId::BERLIN,
            Some(solx_utils::EVMVersion::London) => SpecId::LONDON,
            Some(solx_utils::EVMVersion::Paris) => SpecId::MERGE,
            Some(solx_utils::EVMVersion::Shanghai) => SpecId::SHANGHAI,
            Some(solx_utils::EVMVersion::Cancun) => SpecId::CANCUN,
            Some(solx_utils::EVMVersion::Prague) => SpecId::PRAGUE,
            Some(solx_utils::EVMVersion::Osaka) | None => SpecId::OSAKA,
        }
    }

    /// Default Ethereum chain ID.
    pub const CHAIND_ID: u64 = 1;
    /// Default gas price.
    pub const GAS_PRICE: u64 = 0;
    /// Default coinbase.
    pub const COIN_BASE: &'static str = "0x7878787878787878787878787878787878787878";
    /// Default `tx.origin`.
    pub const TX_ORIGIN: &'static str = "0x9292929292929292929292929292929292929292";
    /// First transaction blob hash; blob `N` hashes to this value plus `N`.
    /// The value and count mirror solc's EVMHost so upstream semantic tests match.
    pub const TX_BLOB_HASH: &'static str =
        "0x0100000000000000000000000000000000000000000000000000000000000001";
    /// Number of blob hashes attached to runtime transactions.
    pub const TX_BLOB_HASH_COUNT: usize = 2;
    /// Upfront fee for the attached blobs at the minimum blob gas price.
    pub const TX_BLOB_FEE: u64 = Self::TX_BLOB_HASH_COUNT as u64
        * revm::primitives::eip4844::GAS_PER_BLOB
        * revm::primitives::eip4844::MIN_BLOB_GASPRICE;

    /// Block prevrandao.
    pub const BLOCK_PREVRANDAO: &'static str =
        "0xa86c2e601b6c44eb4848f7d23d9df3113fbcac42041c49cbed5000cb4f118777";
    /// Zero block hash.
    pub const BLOCK_HASH: &'static str =
        "0x3737373737373737373737373737373737373737373737373737373737373737";
    /// Default base fee for REVM.
    pub const BASE_FEE: u64 = 0;
    /// Default block gas limit for REVM.
    pub const BLOCK_GAS_LIMIT: u64 = 30000000;
    /// Default current block number.
    pub const BLOCK_NUMBER: u128 = 2;
    /// Default current block timestamp.
    pub const BLOCK_TIMESTAMP: u128 = 30;
    /// Default timestamp step for blocks in the EVM context.
    pub const BLOCK_TIMESTAMP_STEP: u128 = 15;

    /// Gas cost for transaction fee.
    pub const GAS_COST_TRANSACTION_FEE: u64 = 21000;
    /// Gas cost for deployment fee.
    pub const GAS_COST_DEPLOYMENT_FEE: u64 = 32000;
    /// Gas cost per zero byte in calldata.
    pub const GAS_COST_PER_ZERO_CALLDATA_BYTE: u64 = 4;
    /// Gas cost per non-zero byte in calldata.
    pub const GAS_COST_PER_NON_ZERO_CALLDATA_BYTE: u64 = 16;
    /// Gas cost per byte in runtime code.
    pub const GAS_COST_PER_RUNTIME_CODE_BYTE: u64 = 200;

    ///
    /// A shortcut constructor.
    ///
    pub fn new(enable_trace: bool) -> Self {
        let mut evm = if enable_trace {
            REVM::Tracing(Evm::new_with_inspector(
                Self::context(),
                TracerEip3155::new_stdout(),
                EthInstructions::new_mainnet_with_spec(Self::spec_id()),
                EthPrecompiles::new(Self::spec_id()),
            ))
        } else {
            REVM::Default(Evm::new(
                Self::context(),
                EthInstructions::new_mainnet_with_spec(Self::spec_id()),
                EthPrecompiles::new(Self::spec_id()),
            ))
        };
        match &mut evm {
            REVM::Default(evm) => Self::set_data(evm),
            REVM::Tracing(evm) => Self::set_data(evm),
        }
        evm
    }

    ///
    /// Executes the transaction.
    ///
    pub fn execute_transaction(
        &mut self,
        tx: revm::context::TxEnv,
    ) -> Result<
        revm::context::result::ExecutionResult,
        revm::context::result::EVMError<
            revm::database_interface::bal::EvmDatabaseError<Infallible>,
        >,
    > {
        match self {
            REVM::Default(vm) => vm.transact_commit(tx),
            REVM::Tracing(vm) => vm.inspect_tx_commit(tx),
        }
    }

    ///
    /// Downloads the necessary compiler executables.
    ///
    pub fn download(executable_download_config_paths: Vec<PathBuf>) -> anyhow::Result<()> {
        let download_time_start = Instant::now();
        println!(
            " {} compiler executables",
            "Downloading".bright_green().bold()
        );
        for config_path in executable_download_config_paths.into_iter() {
            solx_compiler_downloader::Downloader::default().download(config_path.as_path())?;
        }
        println!(
            "    {} downloading compiler executables in {}m{:02}s",
            "Finished".bright_green().bold(),
            download_time_start.elapsed().as_secs() / 60,
            download_time_start.elapsed().as_secs() % 60,
        );

        Ok(())
    }

    ///
    /// Fills a deploy transaction with the given parameters.
    ///
    pub fn new_deploy_transaction(
        caller: Address,
        value: Option<u128>,
        code: Vec<u8>,
    ) -> revm::context::TxEnv {
        revm::context::TxEnv::builder()
            .caller(caller)
            .data(revm::primitives::Bytes::from(code))
            .value(revm::primitives::U256::from(value.unwrap_or_default()))
            .create()
            .gas_price(Self::GAS_PRICE as u128)
            .gas_limit(Self::BLOCK_GAS_LIMIT)
            .build_fill()
    }

    ///
    /// Fills a runtime transaction with the given parameters.
    ///
    pub fn new_runtime_transaction(
        address: Address,
        caller: Address,
        calldata: Calldata,
        value: Option<u128>,
    ) -> revm::context::TxEnv {
        let mut builder = revm::context::TxEnv::builder()
            .caller(caller)
            .data(revm::primitives::Bytes::from(calldata.inner))
            .value(revm::primitives::U256::from(value.unwrap_or_default()))
            .to(address);
        // Blobs exist only from Cancun on. An EIP-4844 transaction is
        // invalid on an older hardfork, so blobs are attached only when the
        // version cell allows them.
        if Self::spec_id().is_enabled_in(revm::primitives::hardfork::SpecId::CANCUN) {
            builder = builder
                .blob_hashes(
                    (0..Self::TX_BLOB_HASH_COUNT)
                        .map(|index| {
                            let hash = U256::from_str(Self::TX_BLOB_HASH).expect("Always valid")
                                + U256::from(index);
                            revm::primitives::B256::from(hash)
                        })
                        .collect(),
                )
                .max_fee_per_blob_gas(revm::primitives::eip4844::MIN_BLOB_GASPRICE as u128);
        }
        builder
            .gas_price(Self::GAS_PRICE as u128)
            .gas_limit(Self::BLOCK_GAS_LIMIT)
            .build_fill()
    }

    ///
    /// Sets the account data and balance.
    ///
    pub fn set_account(&mut self, account: &Address, balance: U256) {
        let address = *account;

        let nonce = self
            .db_mut()
            .basic(address)
            .map(|info| info.map(|info| info.nonce).unwrap_or(1))
            .unwrap_or(1);
        let account_info = revm::state::AccountInfo {
            balance,
            code_hash: revm::primitives::KECCAK_EMPTY,
            code: None,
            nonce,
            account_id: None,
        };

        self.db_mut().insert_account(address, account_info);
    }

    ///
    /// Returns addresses that must be funded for testing.
    ///
    pub fn get_rich_addresses() -> Vec<Address> {
        (0..=9)
            .map(|address_id| {
                format!(
                    "0x121212121212121212121212121212000000{}{}",
                    address_id, "012"
                )
            })
            .map(|string| Address::from_str(&string).unwrap())
            .collect()
    }

    ///
    /// Sets the account storage.
    ///
    pub fn extend_account_storage(&mut self, account: &Address, storage: HashMap<U256, U256>) {
        let address = *account;

        let account_info = self
            .db_mut()
            .basic(address)
            .expect("Always exists")
            .unwrap_or_default();
        let mut existing_storage = self
            .db_mut()
            .cache
            .accounts
            .get(&address)
            .and_then(|account| account.account.as_ref())
            .map(|account| account.storage.to_owned())
            .unwrap_or_default();
        existing_storage.extend(storage);

        self.db_mut()
            .insert_account_with_storage(address, account_info, existing_storage);
    }

    ///
    /// Sets the block data.
    ///
    pub fn set_block_data(
        &mut self,
        number: revm::primitives::U256,
        timestamp: revm::primitives::U256,
    ) {
        let block = match self {
            REVM::Default(evm) => &mut evm.block,
            REVM::Tracing(evm) => &mut evm.block,
        };
        block.number = number;
        block.timestamp = timestamp;
    }

    ///
    /// Returns the calldata gas cost.
    ///
    pub fn calldata_gas_cost(calldata: &[u8]) -> u64 {
        calldata
            .iter()
            .map(|byte| {
                if *byte == 0 {
                    Self::GAS_COST_PER_ZERO_CALLDATA_BYTE
                } else {
                    Self::GAS_COST_PER_NON_ZERO_CALLDATA_BYTE
                }
            })
            .sum::<u64>()
    }

    ///
    /// With the total gas usage, calldata, and init code, returns the gas used for deploy bytecode execution only.
    ///
    pub fn deploy_bytecode_execution_gas(
        total_gas_used: u64,
        calldata_cost: u64,
        deploy_code_size: usize,
        runtime_code_size: usize,
    ) -> u64 {
        let init_code_fee = 2
            * (((deploy_code_size as f64) / (solx_utils::BYTE_LENGTH_FIELD as f64)).ceil() as u64);
        let runtime_code_fee = (runtime_code_size as u64) * Self::GAS_COST_PER_RUNTIME_CODE_BYTE;
        total_gas_used.saturating_sub(
            Self::GAS_COST_TRANSACTION_FEE
                + calldata_cost
                + Self::GAS_COST_DEPLOYMENT_FEE
                + init_code_fee
                + runtime_code_fee,
        )
    }

    ///
    /// With the total gas usage and calldata, returns the gas used for runtime bytecode execution only.
    ///
    pub fn runtime_bytecode_execution_gas(total_gas_used: u64, calldata_cost: u64) -> u64 {
        total_gas_used.saturating_sub(Self::GAS_COST_TRANSACTION_FEE + calldata_cost)
    }

    ///
    /// Immutable reference to the database.
    ///
    pub fn db(&self) -> &revm::database::State<revm::database::EmptyDB> {
        match self {
            REVM::Default(evm) => evm.db(),
            REVM::Tracing(evm) => evm.db(),
        }
    }

    ///
    /// Mutable reference to the database.
    ///
    pub fn db_mut(&mut self) -> &mut revm::database::State<revm::database::EmptyDB> {
        match self {
            REVM::Default(evm) => evm.db_mut(),
            REVM::Tracing(evm) => evm.db_mut(),
        }
    }

    ///
    /// Immutable reference to the context database.
    ///
    pub fn ctx_db(&self) -> &revm::database::State<revm::database::EmptyDB> {
        match self {
            REVM::Default(evm) => evm.ctx.db(),
            REVM::Tracing(evm) => evm.ctx.db(),
        }
    }

    ///
    /// Builds the default context for REVM.
    ///
    fn context() -> Context {
        let mut cache = CacheState::new();
        // Account 0x00 needs to have its code hash on 0.
        cache.insert_account_with_storage(
            Address::from_word(FixedBytes::from(U256::ZERO)),
            AccountInfo {
                balance: U256::from(0_u64),
                code_hash: FixedBytes::from(U256::ZERO),
                code: None,
                nonce: 1,
                account_id: None,
            },
            PlainStorage::default(),
        );
        // Precompile 0x01 needs to have its code hash.
        cache.insert_account_with_storage(
            Address::from_word(FixedBytes::from(U256::from(1_u64))),
            AccountInfo {
                balance: U256::from(1_u64),
                code_hash: FixedBytes::from_str(
                    "0xc5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470",
                )
                .expect("Always valid"),
                code: None,
                nonce: 1,
                account_id: None,
            },
            PlainStorage::default(),
        );

        let mut block_hashes = BlockHashCache::new();
        block_hashes.extend(
            (0..revm::primitives::BLOCK_HASH_HISTORY).map(|block_number| {
                let hash = format!(
                    "0x373737373737373737373737373737373737373737373737373737373737{:04x}",
                    0x3737 + block_number
                );
                (
                    block_number,
                    revm::primitives::B256::from_str(hash.as_str()).expect("Always valid"),
                )
            }),
        );

        let state = revm::database::State::builder()
            .with_cached_prestate(cache)
            .with_block_hashes(block_hashes)
            .with_bundle_update()
            .build();

        Context::new(state, Self::spec_id())
    }

    ///
    /// Sets the initial REVM data.
    ///
    fn set_data<INSP>(
        evm: &mut Evm<
            Context,
            INSP,
            EthInstructions<EthInterpreter, Context>,
            EthPrecompiles,
            EthFrame,
        >,
    ) {
        evm.block.beneficiary =
            revm::primitives::Address::from_str(Self::COIN_BASE).expect("Always valid");
        evm.block.basefee = Self::BASE_FEE;
        evm.block.difficulty =
            revm::primitives::U256::from_str(Self::BLOCK_PREVRANDAO).expect("Always valid");
        evm.block.prevrandao =
            Some(revm::primitives::B256::from_str(Self::BLOCK_PREVRANDAO).expect("Always valid"));
        evm.block.gas_limit = Self::BLOCK_GAS_LIMIT;
        evm.block.timestamp = revm::primitives::U256::from(Self::BLOCK_TIMESTAMP);
        evm.tx.chain_id = Some(Self::CHAIND_ID);
        evm.cfg.disable_nonce_check = true;
        evm.cfg.tx_gas_limit_cap = Some(u64::MAX);
    }
}

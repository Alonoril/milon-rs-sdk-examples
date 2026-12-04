use infra_core::map_err_logged;
use infra_tracing::tests::setup_logger;
use milon_client::{
    self as sdk, AccountProviderExt, TokenProviderExt, WalletFiller, reliable_grpc_transport, token,
};
use milon_idl_core::{Method, Signer as ChainSigner};
use milon_local_wallet::{LocalWallet, MultisigSlot, Signer};
use milon_primitives::{AccountAuthorization, SigningPlan};
use milon_provider::{IdlProviderExt, ProviderBuilder, TransactionRequest};
use milon_rpc_client::RpcClient;
use milon_transport::grpc::GrpcInvokeTransport;
use only_sdk_examples::{
    DemoRpc, build_grpc_config, decode_print::print_transaction_history, errors::ExmErr,
    local_ed25519_signer, wait_for_get_txn,
};
use std::{error::Error, time::Duration};
use tokio::time;

#[path = "app_test_account_provider/vote.rs"]
mod vote;

const DEFAULT_GRPC_URL: &str = "http://dev-node4.milonlabs.com:50051";

async fn create_account(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let owner = account_signer.address();

    let wallet = LocalWallet::new(account_signer);
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    tracing::info!("claim_faucet result: {res:?}");

    // let res = provider
    //     .create_account()
    //     .await
    //     .map_err(map_err_logged!(ExmErr::CreateAccountErr))?;
    // println!("Created account tx_hash: {res}");
    // time::sleep(Duration::from_secs(1)).await;
    //
    // let account = provider
    //     .account(owner)
    //     .await
    //     .map_err(map_err_logged!(ExmErr::AccountErr))?;
    // println!("Created account = {account:?}");
    Ok(())
}

/*
create_multisig tx_hash: HgMc13BLmdZA8FKahLHRBYwqy9fgAExe1h5zBbo8HiXA
multisig list_signers = (Account { bitmap: Bitmap64(7), weight: 6, threshold: 3 },
[(FMUEmtxhU46GzhKF4FW9MLJdQWiLgjiXP9TYRWSrqTpV, 0, 1),
(6TcyBfPdBt1kjsvDZLzmBFnuMaLWiTaAt4RjUr9VA5YD, 1, 2),
(4MfyR4G3NWfVRDWo6iNAHDBZqWMgwZX6FNtMqEW3a9JT, 2, 3)])
 */
async fn create_multisig(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(3)?;
    let pk0 = account_signer.public_key().clone();

    let pk1_signer = local_ed25519_signer(31)?;
    let pk2_signer = local_ed25519_signer(32)?;
    let pk3_signer = local_ed25519_signer(33)?;
    let owner = account_signer.address();

    let wallet = LocalWallet::new(account_signer);
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");
    if res.is_some() {
        time::sleep(Duration::from_secs(1)).await;
    }

    let pks = vec![
        pk0,
        pk1_signer.public_key().clone(),
        pk2_signer.public_key().clone(),
        pk3_signer.public_key().clone(),
    ];
    let res = provider
        .create_multisig(pks, vec![2, 1, 2, 3], 3)
        .await
        .map_err(map_err_logged!(ExmErr::CreateMultisigErr))?;
    println!("create_multisig tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("multisig list_signers = {signers:?}");
    Ok(())
}

/*
add_signer tx_hash: FJHbUCw5p3GJzepNRyyuRB3CP9xVQzT9goA1woomi6ZS
add_signer list_signers = (Account { bitmap: Bitmap64(3), weight: 2, threshold: 1 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 1), (7v54NWdBtkjuAFJrLGsS2SXnuk8nKam81mZJeeYxVFi9, 1, 1)])
*/
async fn add_signer(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let pk1_signer = local_ed25519_signer(11)?;
    let owner = account_signer.address();

    let wallet = LocalWallet::new(account_signer);
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");

    let res = provider
        .add_signer(pk1_signer.public_key().clone(), 1u8)
        .await
        .map_err(map_err_logged!(ExmErr::AddSignerErr))?;
    println!("add_signer tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("add_signer list_signers = {signers:?}");
    Ok(())
}

/*
add_signers tx_hash: 5XNMXrSRfquF1Aiq1rKVNS5uM1rc3hExGhYJPZVdzAqH
add_signers list_signers = (Account { bitmap: Bitmap64(15), weight: 7, threshold: 2 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 1), (7v54NWdBtkjuAFJrLGsS2SXnuk8nKam81mZJeeYxVFi9, 1, 1),
(mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 2), (AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])
 */
async fn add_signers(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let pk2_signer = local_ed25519_signer(12)?;
    let pk3_signer = local_ed25519_signer(13)?;
    let owner = account_signer.address();

    let wallet = LocalWallet::new(account_signer);
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");

    let pks = vec![
        pk2_signer.public_key().clone(),
        pk3_signer.public_key().clone(),
    ];
    let res = provider
        .add_signers(pks, vec![2, 3], 2)
        .await
        .map_err(map_err_logged!(ExmErr::AddSignersErr))?;
    println!("add_signers tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("add_signers list_signers = {signers:?}");
    Ok(())
}

/*
before set_threshold list_signers = (Account { bitmap: Bitmap64(15), weight: 7, threshold: 2 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 1), (7v54NWdBtkjuAFJrLGsS2SXnuk8nKam81mZJeeYxVFi9, 1, 1),
(mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 2), (AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])
*/
async fn set_threshold(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let pk2_signer = local_ed25519_signer(12)?;
    let owner = account_signer.address();

    let slots = vec![
        MultisigSlot::new(0, account_signer),
        MultisigSlot::with_weight(2, 2, pk2_signer),
    ];

    // set_threshold(5) 是由当前 threshold 2 授权的，所以本地多签定义必须先使用 2。交易成功后，
    // 后续交易需要重新按链上 threshold 5 创建钱包，并准备足够权重的本地 signer。
    //
    // 如果 index 或 weight 不是固定值，应以 list_signers(owner) 返回结果为准，不能只按 signer 注册顺序推断。
    let wallet = LocalWallet::new_multisig(owner, slots, 1)?; // 当前链上 threshold，不是即将设置的 5
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");

    let res = provider
        .set_threshold(5)
        .await
        .map_err(map_err_logged!(ExmErr::SetThresholdErr))?;
    println!("set_threshold tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("set_threshold list_signers = {signers:?}");
    Ok(())
}

/*
before remove_signer list_signers = (Account { bitmap: Bitmap64(15), weight: 7, threshold: 5 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 1), (7v54NWdBtkjuAFJrLGsS2SXnuk8nKam81mZJeeYxVFi9, 1, 1),
(mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 2), (AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])

remove_signer tx_hash: D8gfx9jCE4UCnmd8Ub9JeynyzaYmez5iKu9grzQhT1pn
remove_signer list_signers = (Account { bitmap: Bitmap64(13), weight: 6, threshold: 1 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 1), (mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 2),
(AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])
 */
async fn remove_signer(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let pk2_signer = local_ed25519_signer(12)?;
    let pk3_signer = local_ed25519_signer(13)?;
    let owner = account_signer.address();

    let slots = vec![
        MultisigSlot::new(0, account_signer),
        MultisigSlot::with_weight(2, 2, pk2_signer),
        MultisigSlot::with_weight(3, 3, pk3_signer),
    ];

    let wallet = LocalWallet::new_multisig(owner, slots, 5)?;
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");
    if res.is_some() {
        time::sleep(Duration::from_secs(1)).await;
    }

    let res = provider
        .remove_signer(1, 1)
        .await
        .map_err(map_err_logged!(ExmErr::RemoveSignerErr))?;
    println!("remove_signer tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("remove_signer list_signers = {signers:?}");
    Ok(())
}

/*
set_signer_weight tx_hash: AkXwsM8mNE2qxiBVVQbqX9vcETcLYzRES9RsePpYtwYE
set_signer_weight list_signers = (Account { bitmap: Bitmap64(13), weight: 10, threshold: 1 },
[(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 5), (mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 2),
(AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])
 */
async fn set_signer_weight(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let account_signer = local_ed25519_signer(1)?;
    let pk2_signer = local_ed25519_signer(12)?;
    let pk3_signer = local_ed25519_signer(13)?;
    let owner = account_signer.address();

    let slots = vec![
        MultisigSlot::new(0, account_signer),
        MultisigSlot::with_weight(2, 2, pk2_signer),
        MultisigSlot::with_weight(3, 3, pk3_signer),
    ];

    let wallet = LocalWallet::new_multisig(owner, slots, 5)?;
    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");
    if res.is_some() {
        time::sleep(Duration::from_secs(1)).await;
    }

    let res = provider
        .set_signer_weight(0, 5)
        .await
        .map_err(map_err_logged!(ExmErr::SetSignerWeightErr))?;
    println!("set_signer_weight tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("set_signer_weight list_signers = {signers:?}");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _ss = setup_logger(tracing::Level::INFO)?;
    let config = build_grpc_config(DEFAULT_GRPC_URL.to_owned())?;
    let transport = GrpcInvokeTransport::connect(config).await?;
    let client = RpcClient::builder().transport(reliable_grpc_transport(transport), false);
    let rpc = DemoRpc {
        provider: ProviderBuilder::new().connect_client(client),
    };

    // list_signers(&rpc).await?;
    create_account(&rpc).await?;
    // create_multisig(&rpc).await?;
    // add_signer(&rpc).await?;
    // add_signers(&rpc).await?;
    // set_threshold(&rpc).await?;
    // remove_signer(&rpc).await?;
    // set_signer_weight(&rpc).await?;

    // vote::multisig_on_chain(&rpc, vote::VoteKind::Init).await?;
    // vote::multisig_on_chain(&rpc, vote::VoteKind::Vote).await?;
    // vote::multisig_on_chain(&rpc, vote::VoteKind::Info).await?;
    // vote::multisig_on_chain(&rpc, vote::VoteKind::Submit).await?;
    // vote::list_active_votes(&rpc).await?;
    // list_signers(&rpc).await?;
    Ok(())
}

// set_signer_weight list_signers = (
// Account { bitmap: Bitmap64(13), weight: 10, threshold: 5 },
// [(AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9, 0, 3),
// (mBKqcnGotbsSb5vNrdyhzZ5EhqZdids9QYiTRckvi7v, 2, 4),
// (AoVsGaj8MSJ6xwKxfFxo9iZWH3enC8RRTXKH2fx2F8os, 3, 3)])
async fn list_signers(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let owner_signer = local_ed25519_signer(1)?;
    let owner = owner_signer.address();

    let signers = provider
        .list_signers(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListSignersErr))?;
    println!("set_signer_weight list_signers = {signers:?}");

    Ok(())
}

async fn transfer_from_with_ixs(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let token = local_ed25519_signer(b'E')?;
    let token_addr = token.address();
    println!(">>>>>>token(EGL) address: {token_addr}");

    let holder_signer = local_ed25519_signer(1)?;
    let spender_signer = local_ed25519_signer(2)?;

    let holder = holder_signer.address();
    let spender = spender_signer.address();

    // balance
    let view_methods = vec![
        token::BalanceOf {
            token: token_addr,
            account: holder,
        },
        token::BalanceOf {
            token: token_addr,
            account: spender,
        },
    ];
    let balance_of = provider
        .typed_multicall(view_methods.clone())
        .await
        .map_err(map_err_logged!(ExmErr::Multicall2Err))?;
    println!(">>>>>> before balance-of: {balance_of:?}");

    let instructions = vec![
        token::Approve {
            owner: ChainSigner::new(holder),
            token: token_addr,
            spender,
            amount: 202000000,
        }
        .pack()?,
        token::TransferFrom {
            spender: ChainSigner::new(spender),
            token: token_addr,
            from: holder,
            amount: 202000000,
        }
        .pack()?,
    ];

    let mut wallet = LocalWallet::new(holder_signer);
    wallet.register_signer(spender_signer)?;

    let plan = SigningPlan::new(holder)
        .authorize(AccountAuthorization::new(holder, vec![0]).with_payer())
        .authorize(AccountAuthorization::new(spender, vec![1]));
    let request = TransactionRequest::new(instructions)?.with_signing_plan(plan);

    let provider = provider.with_wallet_filler(WalletFiller::new(wallet));
    let tx_hash = provider
        .send_transaction(request)
        .await
        .map_err(map_err_logged!(ExmErr::SendTransactionErr))?;
    println!(">>>>>>transfer_from_with_ixs>>>>>>>submit tx_hash: {tx_hash}");

    let raw: Vec<u8> = wait_for_get_txn(&provider, tx_hash).await?;

    let balance_of = provider
        .typed_multicall(view_methods)
        .await
        .map_err(map_err_logged!(ExmErr::Multicall2Err))?;
    println!(">>>>>> after balance-of: {balance_of:?}");

    let history = sdk::decode_transaction_history(&raw)?;
    print_transaction_history(&history);
    Ok(())
}

fn metadata() -> token::Metadata {
    token::Metadata {
        name: "Egal".to_owned(),
        symbol: "EGL".to_owned(),
        decimals: 9,
        icon: "https://milon.com/egl_icon.png".to_owned(),
        uri: "https://milon.com/egl.json".to_owned(),
    }
}

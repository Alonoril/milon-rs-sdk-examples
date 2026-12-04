use infra_core::map_err_logged;
use milon_client::{
    self as sdk, AccountProviderExt, TokenProviderExt, WalletFiller, account::VoteProposal,
};
use milon_idl_core::{Bitmap64 as IdlBitmap64, Method, Signer as ChainSigner, WriteMethod};
use milon_local_wallet::{LocalWallet, MultisigSlot, Signer};
use milon_primitives::{AccountAuthorization, B256, SigningPlan};
use milon_provider::{Provider, TransactionRequest};
use only_sdk_examples::{
    DemoRpc, decode_print::print_transaction_history, errors::ExmErr, local_ed25519_signer,
    wait_for_get_txn,
};
use std::{error::Error, time::Duration};
use tokio::time;

async fn vote_init(
    rpc: &DemoRpc,
    wallet: &LocalWallet,
    proposal: VoteProposal,
    proposal_hash: B256,
) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    // let account_signer = local_ed25519_signer(1)?;
    // let pk2_signer = local_ed25519_signer(12)?;
    // let pk3_signer = local_ed25519_signer(13)?;
    // let owner = account_signer.address();
    //
    // let slots = vec![
    //     MultisigSlot::new(0, account_signer),
    //     MultisigSlot::with_weight(2, 2, pk2_signer),
    //     MultisigSlot::with_weight(3, 3, pk3_signer),
    // ];
    //
    // let wallet = LocalWallet::new_multisig(owner, slots, 5)?;
    let (wallet, owner) = (wallet.clone(), wallet.default_account());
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
        .vote_init(proposal)
        .await
        .map_err(map_err_logged!(ExmErr::VoteInitErr))?;
    println!("vote_init tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let vote_info = provider
        .get_vote(owner, proposal_hash)
        .await
        .map_err(map_err_logged!(ExmErr::GetVoteErr))?;
    if vote_info.0.proposal_tx_hash != res {
        return Err(
            "the current registration belongs to a different first-vote transaction".into(),
        );
    }
    println!("vote_init vote_info = {vote_info:?}");

    Ok(())
}

async fn vote(
    rpc: &DemoRpc,
    wallet: &LocalWallet,
    proposal_hash: B256,
) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    // let account_signer = local_ed25519_signer(1)?;
    // let pk2_signer = local_ed25519_signer(12)?;
    // let pk3_signer = local_ed25519_signer(13)?;
    // let owner = account_signer.address();
    //
    // let slots = vec![
    //     MultisigSlot::new(0, account_signer),
    //     MultisigSlot::with_weight(2, 2, pk2_signer),
    //     MultisigSlot::with_weight(3, 3, pk3_signer),
    // ];
    // let wallet = LocalWallet::new_multisig(owner, slots, 5)?;
    let (wallet, owner) = (wallet.clone(), wallet.default_account());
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
        .vote(proposal_hash)
        .await
        .map_err(map_err_logged!(ExmErr::VoteErr))?;
    println!("vote tx_hash: {res}");
    time::sleep(Duration::from_secs(1)).await;

    let vote_info = provider
        .get_vote(owner, proposal_hash)
        .await
        .map_err(map_err_logged!(ExmErr::GetVoteErr))?;
    println!("vote vote_info = {vote_info:?}");
    Ok(())
}

pub(super) enum VoteKind {
    Init,
    Vote,
    Info,
    Submit,
}

pub(super) async fn multisig_on_chain(rpc: &DemoRpc, kind: VoteKind) -> Result<(), Box<dyn Error>> {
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

    let ix = sdk::account::SetSignerWeight {
        owner: ChainSigner::new(owner),
        index: 2,
        weight: 4,
    };
    let proposal = VoteProposal {
        instructions: vec![ix.clone().pack()?.into_vec()],
        auth_bit: IdlBitmap64::from_raw(1),
    };
    let proposal_hash = proposal.proposal_hash(rpc.provider.chain_id().await?);

    match kind {
        VoteKind::Init => vote_init(rpc, &wallet, proposal, proposal_hash).await,
        VoteKind::Vote => vote(rpc, &wallet, proposal_hash).await,
        VoteKind::Submit => submit_after_multisig_on_chain(rpc, &wallet, ix).await,
        VoteKind::Info => {
            let vote_info = rpc
                .provider
                .get_vote(owner, proposal_hash)
                .await
                .map_err(map_err_logged!(ExmErr::GetVoteErr))?;
            println!("vote_init vote_info = {vote_info:?}");
            Ok(())
        },
    }
}

async fn submit_after_multisig_on_chain<M: WriteMethod + Send + 'static>(
    rpc: &DemoRpc,
    wallet: &LocalWallet,
    ix: M,
) -> Result<(), Box<dyn Error>> {
    let owner = wallet.default_account();
    let account_signer = local_ed25519_signer(1)?;
    let pk2_signer = local_ed25519_signer(12)?;
    let pk3_signer = local_ed25519_signer(13)?;
    let relayer_signer = local_ed25519_signer(2)?;
    let slots = vec![
        MultisigSlot::new(0, account_signer),
        MultisigSlot::with_weight(2, 2, pk2_signer),
        MultisigSlot::with_weight(3, 3, pk3_signer),
    ];
    let payer = relayer_signer.address();
    let mut payer_wallet = LocalWallet::new(relayer_signer);
    payer_wallet.register_multisig(owner, 5, slots)?;
    let provider = rpc
        .provider
        .with_wallet_filler(WalletFiller::new(payer_wallet));

    let res = provider
        .claim_faucet_with_cooldown_remaining()
        .await
        .map_err(map_err_logged!(ExmErr::ClaimFaucetWithCooldownRemaining))?;
    println!("claim_faucet result: {res:?}");
    if res.is_some() {
        time::sleep(Duration::from_secs(1)).await;
    }

    let plan = SigningPlan::new(payer)
        .authorize(AccountAuthorization::new(owner, vec![0]))
        .authorize(AccountAuthorization::new(payer, Vec::new()).with_payer());
    let request = TransactionRequest::from_method(ix)?
        .with_payer(payer)
        .with_signing_plan(plan);
    let tx_hash = provider
        .send_voted_transaction(request)
        .await
        .map_err(map_err_logged!(ExmErr::SendVotedTransactionErr))?;
    println!("submit_after_vote tx_hash: {tx_hash}");

    let raw: Vec<u8> = wait_for_get_txn(&provider, tx_hash).await?;
    let history = sdk::decode_transaction_history(&raw)?;
    print_transaction_history(&history);
    if let Some(error) = history.receipt.error {
        return Err(format!("proposal execution failed with code {error}").into());
    }
    Ok(())
}

pub(super) async fn list_active_votes(rpc: &DemoRpc) -> Result<(), Box<dyn Error>> {
    let provider = &rpc.provider;
    let owner_signer = local_ed25519_signer(1)?;
    let owner = owner_signer.address();

    let infos = provider
        .list_active_votes(owner)
        .await
        .map_err(map_err_logged!(ExmErr::ListActiveVotesErr))?;
    println!("active votes: {}", infos.len());
    for info in infos {
        println!(
            "vote info proposal_hash: {} {} {} {}",
            info.0.proposal_hash, info.0.proposal_tx_hash, info.2, info.0.expires_at_ms
        );
    }

    Ok(())
}

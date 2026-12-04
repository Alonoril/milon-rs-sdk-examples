use milon_client::{
    self as sdk, AccountProviderExt, NATIVE_TOKEN, TokenProviderExt, WalletFiller,
    account::{VoteProposal, events::VoteExecuted},
    token,
};
use milon_idl_core::{Method, Signer as InstructionSigner};
use milon_local_wallet::{LocalSigner, LocalWallet, MultisigSlot, SignatureAlgorithm, Signer};
use milon_primitives::{AccountAuthorization, Bitmap64, SigningPlan, TxHash};
use milon_provider::{Provider, TransactionRequest};
use only_sdk_examples::{DemoRpc, wait_for_get_txn};
use std::error::Error;

const DEFAULT_HTTP_RPC_URL: &str = "http://dev-node4.milonlabs.com:6280/v1/rpc";

fn fresh_signer() -> Result<LocalSigner, Box<dyn Error>> {
    Ok(LocalSigner::random(SignatureAlgorithm::FnDsa512)?)
}

async fn committed_receipt(
    provider: &impl Provider,
    tx_hash: TxHash,
) -> Result<
    sdk::TxReceipt<sdk::TransactionMetadataResource, sdk::TransactionMetadataEvent>,
    Box<dyn Error>,
> {
    let wire = wait_for_get_txn(provider, tx_hash).await?;
    let receipt = sdk::decode_transaction_history_metadata(&wire)?.receipt;
    if let Some(code) = receipt.error {
        return Err(format!("transaction {tx_hash} failed with code {code}").into());
    }
    Ok(receipt)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let rpc = DemoRpc::connect(DEFAULT_HTTP_RPC_URL)?;
    let owner_signer = fresh_signer()?;
    let first_signer = fresh_signer()?;
    let second_signer = fresh_signer()?;
    let relayer_signer = fresh_signer()?;
    let owner = owner_signer.address();
    let relayer = relayer_signer.address();
    println!("test multisig owner: {owner}; relayer: {relayer}");

    let owner_provider = rpc
        .provider
        .with_wallet_filler(WalletFiller::new(LocalWallet::new(owner_signer)));
    let relayer_wallet = LocalWallet::new(relayer_signer);
    let relayer_provider = rpc
        .provider
        .with_wallet_filler(WalletFiller::new(relayer_wallet.clone()));
    for provider in [&owner_provider, &relayer_provider] {
        let hash = provider.claim_faucet().await?;
        committed_receipt(provider, hash).await?;
        println!("funded test account: {hash}");
    }

    let create_hash = owner_provider
        .create_multisig(
            vec![*first_signer.public_key(), *second_signer.public_key()],
            vec![1, 1],
            2,
        )
        .await?;
    committed_receipt(&rpc.provider, create_hash).await?;
    println!("created multisig: {create_hash}");

    let instruction = token::Transfer {
        from: InstructionSigner::new(owner),
        token: NATIVE_TOKEN,
        to: relayer,
        amount: 1,
    }
    .pack()?;
    let proposal = VoteProposal {
        instructions: vec![instruction.as_slice().to_vec()],
        auth_bit: Bitmap64::from_raw(1),
    };
    let proposal_hash = proposal.proposal_hash(rpc.provider.chain_id().await?);
    let first_slot = MultisigSlot::new(0, first_signer);
    let second_slot = MultisigSlot::new(1, second_signer);
    let first_voter =
        rpc.provider
            .with_wallet_filler(WalletFiller::new(LocalWallet::new_multisig(
                owner,
                vec![first_slot.clone()],
                1,
            )?));
    let second_voter =
        rpc.provider
            .with_wallet_filler(WalletFiller::new(LocalWallet::new_multisig(
                owner,
                vec![second_slot.clone()],
                1,
            )?));

    let proposal_tx_hash = first_voter
        .vote_init(proposal.clone())
        .await
        .map_err(|error| format!("VoteInit submission failed: {error}"))?;
    println!("submitted first vote: {proposal_tx_hash}");
    committed_receipt(&rpc.provider, proposal_tx_hash).await?;
    let (meta, _, ready) = rpc.provider.get_vote(owner, proposal_hash).await?;
    if ready || meta.proposal_tx_hash != proposal_tx_hash {
        return Err("unexpected first-vote state".into());
    }
    if rpc.provider.get_vote_proposal(owner, proposal_hash).await? != proposal {
        return Err("stored proposal differs from submitted instructions".into());
    }
    println!("first vote: {proposal_tx_hash}; proposal: {proposal_hash}");

    let vote_hash = second_voter.vote(proposal_hash).await?;
    committed_receipt(&rpc.provider, vote_hash).await?;
    let (meta, _, ready) = rpc.provider.get_vote(owner, proposal_hash).await?;
    if !ready || meta.proposal_tx_hash != proposal_tx_hash {
        return Err("unexpected state after second vote".into());
    }
    println!("second vote: {vote_hash}");

    let mut relayer_wallet = relayer_wallet;
    relayer_wallet.register_multisig(owner, 2, vec![first_slot, second_slot])?;
    let executor = rpc
        .provider
        .with_wallet_filler(WalletFiller::new(relayer_wallet));
    let plan = SigningPlan::new(relayer)
        .authorize(AccountAuthorization::new(owner, vec![0]))
        .authorize(AccountAuthorization::new(relayer, Vec::new()).with_payer());
    let request = TransactionRequest::new(vec![instruction])?
        .with_payer(relayer)
        .with_signing_plan(plan);
    let execution_tx_hash = executor.send_voted_transaction(request).await?;
    let receipt = committed_receipt(&rpc.provider, execution_tx_hash).await?;
    let expected_event = postcard::to_allocvec(&VoteExecuted {
        owner,
        proposal_hash,
        proposal_tx_hash,
    })?;
    if !receipt
        .events
        .iter()
        .any(|event| event.type_tag == VoteExecuted::TYPE_TAG && event.raw_data == expected_event)
    {
        return Err("execution receipt has no matching VoteExecuted event".into());
    }
    println!("confirmed execution and VoteExecuted: {execution_tx_hash}");
    Ok(())
}

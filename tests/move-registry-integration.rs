use anchor_lang::prelude::*;
use solana_program_test::*;
use solana_sdk::{
    account::Account,
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use move_registry::program::MoveRegistry;
use move_registry::state::{Move, MoveRegistryAccount};

#[tokio::test]
async fn test_mint_verify_and_distribute_royalties() {
    let program_id = MoveRegistry::id();
    
    // Setup test context
    let mut context = ProgramTest::new(
        "move_registry",
        program_id,
        processor!(move_registry::entry)
    ).start_with_context().await;

    // Create accounts
    let payer = &context.payer;
    let move_creator = Keypair::new();
    let verifier = Keypair::new();
    let royalty_recipient_1 = Keypair::new();
    let royalty_recipient_2 = Keypair::new();
    
    // Airdrop SOL to accounts
    request_airdrop(&mut context, &move_creator.pubkey(), 10_000_000_000).await;
    request_airdrop(&mut context, &verifier.pubkey(), 10_000_000_000).await;
    request_airdrop(&mut context, &royalty_recipient_1.pubkey(), 10_000_000_000).await;
    request_airdrop(&mut context, &royalty_recipient_2.pubkey(), 10_000_000_000).await;

    // Create move registry account
    let move_registry_keypair = Keypair::new();
    let move_registry_pubkey = move_registry_keypair.pubkey();
    
    let move_registry_seeds = &[b"move_registry", &[0u8]];
    let (move_registry_pda, _move_registry_bump) = Pubkey::find_program_address(
        move_registry_seeds,
        &program_id
    );

    // Create move account
    let move_keypair = Keypair::new();
    let move_pubkey = move_keypair.pubkey();
    
    let move_seeds = &[b"move", move_pubkey.as_ref(), &[0u8]];
    let (move_pda, _move_bump) = Pubkey::find_program_address(
        move_seeds,
        &program_id
    );

    // Test 1: Mint a new move
    let mint_ix = move_registry::instruction::MintMove {
        name: "Test Move".to_string(),
        description: "A test move for integration".to_string(),
        move_type: "Physical".to_string(),
        power: 100,
        accuracy: 95,
        pp: 20,
        priority: 0,
        effect: "None".to_string(),
        target: "Single".to_string(),
        contest_type: "Cool".to_string(),
        price: 1000000, // 0.001 SOL
        royalty_percentage: 10, // 10% royalty
        royalty_recipients: vec![
            royalty_recipient_1.pubkey(),
            royalty_recipient_2.pubkey(),
        ],
        royalty_splits: vec![7000, 3000], // 70% and 30% of royalty portion
    };

    let accounts = move_registry::accounts::MintMove {
        move_account: move_pubkey,
        creator: move_creator.pubkey(),
        move_registry: move_registry_pda,
        system_program: solana_program::system_program::id(),
    };

    let transaction = Transaction::new_signed_with_payer(
        &[instruction::Instruction {
            program_id,
            accounts: accounts.to_account_metas(None),
            data: mint_ix.data(),
        }],
        Some(&payer.pubkey()),
        &[&payer, &move_creator, &move_keypair],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(transaction).await.unwrap();

    // Verify move was created
    let move_account = context.banks_client.get_account(move_pubkey).await.unwrap().unwrap();
    assert_eq!(move_account.owner, program_id);
    
    let move_data = Move::try_deserialize(&mut &move_account.data[..]).unwrap();
    assert_eq!(move_data.name, "Test Move");
    assert_eq!(move_data.creator, move_creator.pubkey());
    assert_eq!(move_data.verified, false);
    assert_eq!(move_data.price, 1000000);
    assert_eq!(move_data.royalty_percentage, 10);

    // Test 2: Verify the move
    let verify_ix = move_registry::instruction::VerifyMove {
        is_verified: true,
    };

    let verify_accounts = move_registry::accounts::VerifyMove {
        move_account: move_pubkey,
        verifier: verifier.pubkey(),
        move_registry: move_registry_pda,
    };

    let transaction = Transaction::new_signed_with_payer(
        &[instruction::Instruction {
            program_id,
            accounts: verify_accounts.to_account_metas(None),
            data: verify_ix.data(),
        }],
        Some(&payer.pubkey()),
        &[&payer, &verifier],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(transaction).await.unwrap();

    // Verify move was verified
    let move_account = context.banks_client.get_account(move_pubkey).await.unwrap().unwrap();
    let move_data = Move::try_deserialize(&mut &move_account.data[..]).unwrap();
    assert_eq!(move_data.verified, true);

    // Test 3: Trigger royalty distribution through a purchase
    let buyer = Keypair::new();
    request_airdrop(&mut context, &buyer.pubkey(), 10_000_000_000).await;

    // Get initial balances
    let initial_creator_balance = context.banks_client.get_balance(move_creator.pubkey()).await.unwrap();
    let initial_royalty_recipient_1_balance = context.banks_client.get_balance(royalty_recipient_1.pubkey()).await.unwrap();
    let initial_royalty_recipient_2_balance = context.banks_client.get_balance(royalty_recipient_2.pubkey()).await.unwrap();

    let purchase_ix = move_registry::instruction::PurchaseMove {
        amount: 1000000, // 0.001 SOL
    };

    let purchase_accounts = move_registry::accounts::PurchaseMove {
        move_account: move_pubkey,
        buyer: buyer.pubkey(),
        creator: move_creator.pubkey(),
        move_registry: move_registry_pda,
        system_program: solana_program::system_program::id(),
    };

    let transaction = Transaction::new_signed_with_payer(
        &[instruction::Instruction {
            program_id,
            accounts: purchase_accounts.to_account_metas(None),
            data: purchase_ix.data(),
        }],
        Some(&payer.pubkey()),
        &[&payer, &buyer],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(transaction).await.unwrap();

    // Check final balances
    let final_creator_balance = context.banks_client.get_balance(move_creator.pubkey()).await.unwrap();
    let final_royalty_recipient_1_balance = context.banks_client.get_balance(royalty_recipient_1.pubkey()).await.unwrap();
    let final_royalty_recipient_2_balance = context.banks_client.get_balance(royalty_recipient_2.pubkey()).await.unwrap();

    // Calculate expected royalties (10% of 1000000 = 100000)
    let total_royalty = 100000;
    let expected_royalty_1 = total_royalty * 70 / 100; // 70000
    let expected_royalty_2 = total_royalty * 30 / 100; // 30000
    let expected_creator_earnings = 1000000 - total_royalty; // 900000

    // Verify balances changed as expected (accounting for transaction fees)
    assert!(final_creator_balance > initial_creator_balance + expected_creator_earnings - 10000);
    assert!(final_royalty_recipient_1_balance > initial_royalty_recipient_1_balance + expected_royalty_1 - 5000);
    assert!(final_royalty_recipient_2_balance > initial_royalty_recipient_2_balance + expected_royalty_2 - 5000);
}

#[tokio::test]
async fn test_mint_move_with_invalid_royalty_splits() {
    let program_id = MoveRegistry::id();
    
    let mut context = ProgramTest::new(
        "move_registry",
        program_id,
        processor!(move_registry::entry)
    ).start_with_context().await;

    let payer = &context.payer;
    let move_creator = Keypair::new();
    
    request_airdrop(&mut context, &move_creator.pubkey(), 10_000_000_000).await;

    let move_keypair = Keypair::new();
    let move_pubkey = move_keypair.pubkey();
    
    let move_registry_seeds = &[b"move_registry", &[0u8]];
    let (move_registry_pda, _move_registry_bump) = Pubkey::find_program_address(
        move_registry_seeds,
        &program_id
    );

    // Test invalid royalty splits (doesn't sum to 10000)
    let mint_ix = move_registry::instruction::MintMove {
        name: "Invalid Move".to_string(),
        description: "Move with invalid royalty splits".to_string(),
        move_type: "Special".to_string(),
        power: 80,
        accuracy: 100,
        pp: 15,
        priority: 1,
        effect: "Status".to_string(),
        target: "All".to_string(),
        contest_type: "Beauty".to_string(),
        price: 500000,
        royalty_percentage: 5,
        royalty_recipients: vec![
            Pubkey::new_unique(),
            Pubkey::new_unique(),
        ],
        royalty_splits: vec![6000, 5000], // Invalid: sums to 11000
    };

    let accounts = move_registry::accounts::MintMove {
        move_account: move_pubkey,
        creator: move_creator.pubkey(),
        move_registry: move_registry_pda,
        system_program: solana_program::system_program::id(),
    };

    let transaction = Transaction::new_signed_with_payer(
        &[instruction::Instruction {
            program_id,
            accounts: accounts.to_account_metas(None),
            data: mint_ix.data(),
        }],
        Some(&payer.pubkey()),
        &[&payer, &move_creator, &move_keypair],
        context.last_blockhash,
    );

    // This should fail
    let result = context.banks_client.process_transaction(transaction).await;
    assert!(result.is_err());
}

async fn request_airdrop(context: &mut ProgramTestContext, pubkey: &Pubkey, lamports: u64) {
    let transaction = Transaction::new_signed_with_payer(
        &[solana_sdk::system_instruction::transfer(
            &context.payer.pubkey(),
            pubkey,
            lamports,
        )],
        Some(&context.payer.pubkey()),
        &[&context.payer],
        context.last_blockhash,
    );

    context.banks_client.process_transaction(transaction).await.unwrap();
}
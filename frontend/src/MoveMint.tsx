import React, { useState, useEffect } from 'react';
import { Connection, PublicKey, Transaction, SystemProgram } from '@solana/web3.js';
import { useWallet, useConnection } from '@solana/wallet-adapter-react';

// Define the Move NFT interface
interface MoveNFT {
  mint: string;
  name: string;
  description: string;
  image: string;
}

const MoveRegistryComponent: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey, sendTransaction, connected } = useWallet();
  const [moveNFTs, setMoveNFTs] = useState<MoveNFT[]>([]);
  const [loading, setLoading] = useState<boolean>(false);
  const [minting, setMinting] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  // MoveRegistry program ID (replace with actual program ID)
  const MOVE_REGISTRY_PROGRAM_ID = new PublicKey('YOUR_MOVE_REGISTRY_PROGRAM_ID_HERE');
  
  // Mint a new Move NFT
  const mintMoveNFT = async () => {
    if (!publicKey) {
      setError('Wallet not connected');
      return;
    }

    try {
      setMinting(true);
      setError(null);

      // Create mint instruction (simplified - you'll need to implement actual program logic)
      const mintInstruction = SystemProgram.transfer({
        fromPubkey: publicKey,
        toPubkey: MOVE_REGISTRY_PROGRAM_ID,
        lamports: 10000000, // 0.01 SOL fee
      });

      const transaction = new Transaction().add(mintInstruction);
      
      // Send transaction
      const signature = await sendTransaction(transaction, connection);
      await connection.confirmTransaction(signature, 'confirmed');
      
      // Refresh NFTs after minting
      fetchMoveNFTs();
    } catch (err) {
      setError(`Minting failed: ${err instanceof Error ? err.message : 'Unknown error'}`);
    } finally {
      setMinting(false);
    }
  };

  // Fetch user's Move NFTs
  const fetchMoveNFTs = async () => {
    if (!publicKey) return;

    try {
      setLoading(true);
      setError(null);

      // This is a placeholder - you'll need to implement actual NFT fetching logic
      // based on your MoveRegistry program's data structure
      const mockNFTs: MoveNFT[] = [
        {
          mint: 'mock_mint_1',
          name: 'Move NFT #1',
          description: 'A sample Move NFT',
          image: 'https://via.placeholder.com/150'
        },
        {
          mint: 'mock_mint_2',
          name: 'Move NFT #2',
          description: 'Another sample Move NFT',
          image: 'https://via.placeholder.com/150'
        }
      ];

      setMoveNFTs(mockNFTs);
    } catch (err) {
      setError(`Failed to fetch NFTs: ${err instanceof Error ? err.message : 'Unknown error'}`);
    } finally {
      setLoading(false);
    }
  };

  // Fetch NFTs when wallet connects
  useEffect(() => {
    if (connected && publicKey) {
      fetchMoveNFTs();
    }
  }, [connected, publicKey]);

  return (
    <div className="move-registry-container">
      <h2>Move Registry</h2>
      
      {!connected ? (
        <p>Please connect your Phantom wallet to continue</p>
      ) : (
        <>
          <div className="mint-section">
            <button 
              onClick={mintMoveNFT} 
              disabled={minting}
              className="mint-button"
            >
              {minting ? 'Minting...' : 'Mint Move NFT'}
            </button>
          </div>

          {error && (
            <div className="error-message">
              {error}
            </div>
          )}

          <div className="nfts-section">
            <h3>Your Move NFTs</h3>
            
            {loading ? (
              <p>Loading NFTs...</p>
            ) : moveNFTs.length === 0 ? (
              <p>No Move NFTs found</p>
            ) : (
              <div className="nfts-grid">
                {moveNFTs.map((nft) => (
                  <div key={nft.mint} className="nft-card">
                    <img src={nft.image} alt={nft.name} />
                    <h4>{nft.name}</h4>
                    <p>{nft.description}</p>
                    <p className="mint-address">{nft.mint}</p>
                  </div>
                ))}
              </div>
            )}
          </div>
        </>
      )}

      <style jsx>{`
        .move-registry-container {
          max-width: 1200px;
          margin: 0 auto;
          padding: 20px;
        }
        
        .mint-section {
          margin: 20px 0;
          text-align: center;
        }
        
        .mint-button {
          background-color: #9945FF;
          color: white;
          border: none;
          padding: 12px 24px;
          border-radius: 8px;
          font-size: 16px;
          cursor: pointer;
          transition: background-color 0.3s;
        }
        
        .mint-button:hover:not(:disabled) {
          background-color: #7a37cc;
        }
        
        .mint-button:disabled {
          opacity: 0.6;
          cursor: not-allowed;
        }
        
        .error-message {
          background-color: #fee;
          color: #c33;
          padding: 12px;
          border-radius: 8px;
          margin: 16px 0;
        }
        
        .nfts-section {
          margin-top: 32px;
        }
        
        .nfts-grid {
          display: grid;
          grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
          gap: 20px;
          margin-top: 16px;
        }
        
        .nft-card {
          border: 1px solid #ddd;
          border-radius: 12px;
          padding: 16px;
          text-align: center;
          background: white;
          box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }
        
        .nft-card img {
          width: 100%;
          height: 200px;
          object-fit: cover;
          border-radius: 8px;
          margin-bottom: 12px;
        }
        
        .mint-address {
          font-size: 12px;
          color: #666;
          word-break: break-all;
        }
      `}</style>
    </div>
  );
};

export default MoveRegistryComponent;
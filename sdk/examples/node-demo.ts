import { FheSwapSDK } from '../src/index';
import { Keypair } from '@solana/web3.js';

async function demo() {
  console.log('🚀 Starting FHE Swap SDK Node.js Demo');

  // Generate a test keypair
  const keypair = Keypair.generate();
  console.log('📍 Generated test keypair:', keypair.publicKey.toString());

  // Initialize the SDK
  const sdk = new FheSwapSDK(
    'https://api.devnet.solana.com',
    keypair.secretKey,
    {
      rpcUrl: 'https://api.devnet.solana.com',
      coprocessorUrl: 'http://localhost:8080',
      moneroRpcUrl: 'http://localhost:18083',
    }
  );

  try {
    console.log('🔧 Initializing SDK...');
    await sdk.initialize();
    console.log('✅ SDK initialized successfully');

    // Generate FHE keys
    console.log('🔑 Generating FHE keys...');
    const fheKeys = await sdk.generateFHEKeys();
    console.log('✅ FHE keys generated:', {
      publicKey: `${fheKeys.publicKey.length} bytes`,
      privateKey: `${fheKeys.privateKey.length} bytes`,
    });

    // Create a sample swap configuration
    const swapConfig = {
      direction: 0 as const, // SOL → XMR
      amount: 0.01, // 0.01 SOL
      xmrAddress: '4A3fFgZ5KjHnPrtX8Kj9PvzS9P8Q1x2x3Y8Z9A8B8C7D6E5F4G3H2I1J',
      ciphertext: new Uint8Array(8192), // Placeholder 
    };

    console.log('🔄 Creating swap configuration...', swapConfig);

    // Validate Monero address
    const isValid = await sdk.monero.validateAddress(swapConfig.xmrAddress);
    console.log('✅ Monero address validation:', isValid ? 'Valid' : 'Invalid');

    // Note: In a real demo, we would continue with:
    // 1. Configuring FHE encryption
    // 2. Creating the swap on Solana
    // 3. Monitoring the Monero blockchain
    // 4. Completing the atomic swap

    console.log('✅ Demo completed successfully!');

  } catch (error) {
    console.error('❌ Demo failed:', error);
  }
}

// Run the demo
demo().catch(console.error);
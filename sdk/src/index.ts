export * from './types';
export * from './fhe';
export * from './solana';
export * from './monero';

import { SolanaClient } from './solana';
import { MoneroClient } from './monero';
import { initFHE, encryptSwapState, generateFHEKeys } from './fhe';
import { SwapConfig, GuardianConfig } from './types';

// Main SDK class
export class FheSwapSDK {
  public solana: SolanaClient;
  public monero: MoneroClient;

  constructor(
    solanaRpcUrl: string,
    privateKey: Uint8Array,
    moneroConfig: GuardianConfig
  ) {
    const keypair = this.keypairFromPrivateKey(privateKey);
    this.solana = new SolanaClient(solanaRpcUrl, keypair);
    this.monero = new MoneroClient(moneroConfig);
  }

  private keypairFromPrivateKey(privateKey: Uint8Array) {
    // Import only in browser environment
    try {
      // @ts-ignore
      const { Keypair } = require('@solana/web3.js');
      return Keypair.fromSecretKey(privateKey);
    } catch {
      throw new Error('solana-web3.js not available');
    }
  }

  async initialize() {
    await initFHE();
  }

  async createSwap(config: SwapConfig) {
    if (!config.ciphertext) {
      throw new Error('Ciphertext is required');
    }

    return this.solana.createSwap(config);
  }

  async releaseSwap(swapAddress: string) {
    const swapPublicKey = this.keypairFromPrivateKey(new Uint8Array(32)).publicKey; // Fix this
    return this.solana.releaseSwap(swapPublicKey);
  }

  async getSwapState(swapAddress: string) {
    const address = this.keypairFromPrivateKey(new Uint8Array(32)).publicKey; // Fix this
    return this.solana.getSwapState(address);
  }

  static async initializeBrowser() {
    if (typeof window === 'undefined') {
      throw new Error('Browser-only functionality');
    }

    await initFHE();
    return generateFHEKeys();
  }
}

// Browser-specific export
export * from './browser';
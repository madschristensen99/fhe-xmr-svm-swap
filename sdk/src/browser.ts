// Browser-specific exports for direct HTML integration

import { initFHE, encryptSwapState, generateFHEKeys } from './fhe';
import type { SwapConfig } from './types';

// Global window export for browser usage
declare global {
  interface Window {
    FheSwap: {
      initialize: () => Promise<void>;
      encrypt: (swapOk: boolean) => Promise<Uint8Array>;
      generateKeys: () => Promise<{ publicKey: Uint8Array; privateKey: Uint8Array }>;
    };
  }
}

// Export browser utilities
if (typeof window !== 'undefined') {
  // Polyfill for Node.js crypto in browser
  if (!window.crypto) {
    window.crypto = (globalThis as any).crypto;
  }

  window.FheSwap = {
    initialize: async () => {
      await initFHE();
    },
    encrypt: async (swapOk: boolean) => {
      const keys = await generateFHEKeys();
      const randomness = crypto.getRandomValues(new Uint8Array(32));
      return encryptSwapState(swapOk, randomness);
    },
    generateKeys: generateFHEKeys,
  };
}

// Export browser-specific utilities
export async function createBrowserSwap(config: {
  direction: 0 | 1;
  solAmount: number;
  xmrAddress: string;
}): Promise<string> {
  const randomness = crypto.getRandomValues(new Uint8Array(32));
  const ciphertext = await encryptSwapState(true, randomness);
  
  return `Browser swap: Direction ${config.direction}, Amount ${config.solAmount} SOL, XMR Addr: ${config.xmrAddress}`;
}
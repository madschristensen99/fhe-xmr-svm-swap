export interface SwapConfig {
  direction: 0 | 1; // 0 = SOL→XMR, 1 = XMR→SOL
  amount: number;
  xmrAddress: string;
  // FHE parameters from WASM library
  publicKey?: Uint8Array;
  ciphertext?: Uint8Array;
}

export interface SwapState {
  escrow: string;
  user: string;
  direction: 0 | 1;
  amount: number;
  ciphertext: Uint8Array;
  xmrAddress: string;
  status: 0 | 1; // 0 = Locked, 1 = Released
}

export interface FHEKeys {
  publicKey: Uint8Array;
  privateKey: Uint8Array;
}

export interface FHECiphertext {
  data: Uint8Array; // 8KiB ciphertext
  commitment: Uint8Array;
}

export interface GuardianConfig {
  rpcUrl: string;
  coprocessorUrl: string;
  moneroRpcUrl: string;
}

export interface MoneroTransaction {
  txHash: string;
  fromAddress: string;
  toAddress: string;
  amount: number;
  confirmations: number;
  isConfirmed: boolean;
}
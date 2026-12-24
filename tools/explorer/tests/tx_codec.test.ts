import { describe, expect, it } from 'vitest';
import serialization from '../../../crates/ufc-core/tests/golden/serialization.json';
import txTypes from '../../../crates/ufc-core/tests/golden/tx_types.json';
import txBuilder from '../../../crates/ufc-ui/tests/golden/tx_builder.json';
import {
  bytesToHex,
  decodeCanonicalHex,
  decodeCanonicalTransaction,
  decodeTransactionEnvelope,
  encodeTransactionEnvelope,
  hexToBytes,
  TX_TYPE_BLOB,
  TX_TYPE_CALL,
  TX_TYPE_CREATE,
  TX_TYPE_STAKE_DEPOSIT,
  TX_TYPE_STAKE_WITHDRAW,
  TX_TYPE_TRANSFER,
  txidHex,
  verifySignatureInWeb,
  type DecodedPayload,
} from '../src/data/txCodec';

function goldenEnvelope(txType: number, payloadHex: string): string {
  const payload = hexToBytes(payloadHex);
  expect(payload.ok).toBe(true);
  if (!payload.ok) return '';
  return bytesToHex(
    encodeTransactionEnvelope({
      formatVersion: 1,
      chainId: 3,
      txType,
      senderPubkey: new Uint8Array(33).fill(0x02),
      nonce: 7n,
      payload: payload.value,
      signature: new Uint8Array(65),
    }),
  );
}

describe('Rust ↔ TS canonical codec golden parity (UFC-181)', () => {
  it('matches serialization.json envelope and blake3 txid', () => {
    const vector = serialization.transactions[0];
    const bytes = hexToBytes(vector.hex);
    expect(bytes.ok).toBe(true);
    if (!bytes.ok) return;

    const decoded = decodeTransactionEnvelope(bytes.value);
    expect(decoded.ok).toBe(true);
    if (!decoded.ok) return;

    expect(decoded.value.formatVersion).toBe(1);
    expect(decoded.value.chainId).toBe(2);
    expect(decoded.value.txType).toBe(TX_TYPE_TRANSFER);
    expect(bytesToHex(decoded.value.senderPubkey)).toBe('02'.repeat(33));
    expect(decoded.value.nonce).toBe(1n);
    expect(bytesToHex(decoded.value.payload)).toBe(Buffer.from('transfer:alice->bob:100', 'utf8').toString('hex'));
    expect(bytesToHex(decoded.value.signature)).toBe('');
    expect(decoded.value.txidHex).toBe(vector.txid_hex);
    expect(txidHex(bytes.value)).toBe(vector.txid_hex);
    expect(bytesToHex(encodeTransactionEnvelope(decoded.value))).toBe(vector.hex);

    const full = decodeCanonicalTransaction(bytes.value);
    expect(full.ok).toBe(false);
    if (!full.ok) {
      expect(full.error.code).toBe('InvalidVersion');
    }
  });

  const expectedPayloads: Record<string, DecodedPayload> = {
    transfer: {
      type: 'Transfer',
      toHex: '11'.repeat(32),
      amount: 1000n,
    },
    create: {
      type: 'Create',
      codeHex: '0061736d01000000',
      codeLen: 8,
    },
    call: {
      type: 'Call',
      contractHex: '22'.repeat(32),
      inputHex: '010203',
      gasLimit: 1_000_000n,
    },
    blob: {
      type: 'Blob',
      dataHex: Buffer.from('ufc-blob-payload', 'utf8').toString('hex'),
      dataLen: 16,
    },
    stake_deposit: {
      type: 'StakeDeposit',
      validatorHex: '33'.repeat(32),
      amount: 1000n,
    },
    stake_withdraw: {
      type: 'StakeWithdraw',
      validatorHex: '33'.repeat(32),
      amount: 400n,
    },
  };

  for (const vector of txTypes.payloads) {
    it(`matches tx_types.json ${vector.name} payload, structure and txid`, () => {
      const hex = goldenEnvelope(vector.tx_type, vector.payload_hex);
      const canonical = hexToBytes(hex);
      expect(canonical.ok).toBe(true);
      if (!canonical.ok) return;
      expect(txidHex(canonical.value)).toBe(vector.txid_hex);

      const decoded = decodeCanonicalHex(hex);
      expect(decoded.ok).toBe(true);
      if (!decoded.ok) return;

      expect(decoded.value.formatVersion).toBe(1);
      expect(decoded.value.chainId).toBe(3);
      expect(decoded.value.txType).toBe(vector.tx_type);
      expect(decoded.value.nonce).toBe(7n);
      expect(decoded.value.txidHex).toBe(vector.txid_hex);
      expect(decoded.value.decodedPayload).toEqual(expectedPayloads[vector.name]);
      expect(bytesToHex(encodeTransactionEnvelope(decoded.value))).toBe(hex);
    });
  }

  it('matches tx_builder.json real signed transfer', () => {
    const decoded = decodeCanonicalHex(txBuilder.canonical_hex);
    expect(decoded.ok).toBe(true);
    if (!decoded.ok) return;

    expect(decoded.value.txidHex).toBe(txBuilder.txid_hex);
    expect(decoded.value.chainId).toBe(txBuilder.chain_id);
    expect(decoded.value.nonce).toBe(BigInt(txBuilder.nonce));
    expect(bytesToHex(decoded.value.payload)).toBe(txBuilder.payload_hex);
    expect(decoded.value.decodedPayload).toEqual({
      type: 'Transfer',
      toHex: '84df8004335d972c1e6a0a66afaa8b97fb0d4031e068e33d3153153993477ddf',
      amount: BigInt(txBuilder.amount),
    });
    expect(decoded.value.signature.length).toBeGreaterThan(0);
  });

  it('rejects broken inputs with typed errors', () => {
    const cases: Array<[string, string]> = [
      ['', 'inspect.error-empty'],
      ['zz', 'inspect.error-invalid-hex'],
      ['abc', 'inspect.error-invalid-hex'],
      ['0000', 'inspect.error-invalid-version'],
      ['0100', 'inspect.error-eof'],
      ['0100020000ffffffff', 'inspect.error-limit'],
    ];
    for (const [input, key] of cases) {
      const result = decodeCanonicalHex(input);
      expect(result.ok).toBe(false);
      if (!result.ok) expect(result.error.messageKey).toBe(key);
    }

    const valid = decodeCanonicalHex(txBuilder.canonical_hex);
    expect(valid.ok).toBe(true);
    if (!valid.ok) return;
    const trailing = hexToBytes(`${txBuilder.canonical_hex}00`);
    expect(trailing.ok).toBe(true);
    if (!trailing.ok) return;
    const trailingResult = decodeCanonicalTransaction(trailing.value);
    expect(trailingResult.ok).toBe(false);
    if (!trailingResult.ok) expect(trailingResult.error.code).toBe('TrailingBytes');
  });

  it('reports honest NotImplemented for web signature verification', () => {
    expect(verifySignatureInWeb()).toEqual({
      ok: false,
      error: { code: 'NotImplemented', feature: 'verify in web', issue: 'UFC-181' },
    });
  });
});

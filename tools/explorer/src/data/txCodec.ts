import { blake3 } from '@noble/hashes/blake3.js';
import type { Key } from '../i18n';

export const FORMAT_VERSION = 1;
export const MAX_PUBKEY_LEN = 65;
export const MAX_PAYLOAD_LEN = 64 * 1024;
export const MAX_SIGNATURE_LEN = 128;
export const MAX_CODE_LEN = 24 * 1024;
export const MIN_STAKE_BASE_UNITS = 1000n;

export const TX_TYPE_TRANSFER = 0x00;
export const TX_TYPE_CREATE = 0x01;
export const TX_TYPE_CALL = 0x02;
export const TX_TYPE_BLOB = 0x03;
export const TX_TYPE_STAKE_DEPOSIT = 0x10;
export const TX_TYPE_STAKE_WITHDRAW = 0x11;

const VALID_CHAIN_IDS: readonly number[] = [1, 2, 3];
const VALID_TX_TYPES: readonly number[] = [
  TX_TYPE_TRANSFER,
  TX_TYPE_CREATE,
  TX_TYPE_CALL,
  TX_TYPE_BLOB,
  TX_TYPE_STAKE_DEPOSIT,
  TX_TYPE_STAKE_WITHDRAW,
];

export type CodecErrorCode =
  | 'InvalidHex'
  | 'InvalidVersion'
  | 'UnexpectedEof'
  | 'LimitExceeded'
  | 'InvalidTag'
  | 'TrailingBytes'
  | 'PayloadTypeMismatch'
  | 'InvalidTxType'
  | 'InvalidChainId'
  | 'ShapeError'
  | 'FileError';

export interface CodecError {
  code: CodecErrorCode;
  field: string;
  messageKey: Key;
}

export type DecodeResult<T> = { ok: true; value: T } | { ok: false; error: CodecError };

export interface TransactionEnvelope {
  formatVersion: number;
  chainId: number;
  txType: number;
  senderPubkey: Uint8Array;
  nonce: bigint;
  payload: Uint8Array;
  signature: Uint8Array;
  canonical: Uint8Array;
  txidHex: string;
}

export type DecodedPayload =
  | { type: 'Transfer'; toHex: string; amount: bigint }
  | { type: 'Create'; codeHex: string; codeLen: number }
  | { type: 'Call'; contractHex: string; inputHex: string; gasLimit: bigint }
  | { type: 'Blob'; dataHex: string; dataLen: number }
  | { type: 'StakeDeposit'; validatorHex: string; amount: bigint }
  | { type: 'StakeWithdraw'; validatorHex: string; amount: bigint };

export interface DisplayField {
  labelKey: Key;
  value: string;
}

export interface DecodedTransaction extends TransactionEnvelope {
  decodedPayload: DecodedPayload;
  payloadTypeKey: Key;
  payloadFields: DisplayField[];
}

export interface NotImplementedError {
  code: 'NotImplemented';
  feature: 'verify in web';
  issue: 'UFC-181';
}

export function verifySignatureInWeb(): { ok: false; error: NotImplementedError } {
  return {
    ok: false,
    error: { code: 'NotImplemented', feature: 'verify in web', issue: 'UFC-181' },
  };
}

export function bytesToHex(bytes: Uint8Array): string {
  let out = '';
  for (const byte of bytes) {
    out += byte.toString(16).padStart(2, '0');
  }
  return out;
}

export function hexToBytes(input: string): DecodeResult<Uint8Array> {
  const text = input.trim().replace(/^0x/i, '').replace(/\s+/g, '');
  if (text.length === 0) {
    return { ok: false, error: { code: 'InvalidHex', field: 'hex', messageKey: 'inspect.error-empty' } };
  }
  if (text.length % 2 !== 0 || !/^[0-9a-fA-F]+$/.test(text)) {
    return { ok: false, error: { code: 'InvalidHex', field: 'hex', messageKey: 'inspect.error-invalid-hex' } };
  }
  const bytes = new Uint8Array(text.length / 2);
  for (let index = 0; index < bytes.length; index += 1) {
    bytes[index] = Number.parseInt(text.slice(index * 2, index * 2 + 2), 16);
  }
  return { ok: true, value: bytes };
}

export function txidHex(canonical: Uint8Array): string {
  return bytesToHex(blake3(canonical));
}

class Reader {
  private pos = 0;

  constructor(private readonly bytes: Uint8Array) {}

  take(n: number, field: string): DecodeResult<Uint8Array> {
    const got = this.bytes.length - this.pos;
    if (n > got) {
      return {
        ok: false,
        error: { code: 'UnexpectedEof', field, messageKey: 'inspect.error-eof' },
      };
    }
    const start = this.pos;
    this.pos += n;
    return { ok: true, value: this.bytes.subarray(start, start + n) };
  }

  u8(field: string): DecodeResult<number> {
    const taken = this.take(1, field);
    return taken.ok ? { ok: true, value: taken.value[0] } : taken;
  }

  u16(field: string): DecodeResult<number> {
    const taken = this.take(2, field);
    if (!taken.ok) return taken;
    return { ok: true, value: new DataView(taken.value.buffer, taken.value.byteOffset, 2).getUint16(0, true) };
  }

  u32(field: string): DecodeResult<number> {
    const taken = this.take(4, field);
    if (!taken.ok) return taken;
    return { ok: true, value: new DataView(taken.value.buffer, taken.value.byteOffset, 4).getUint32(0, true) };
  }

  u64(field: string): DecodeResult<bigint> {
    const taken = this.take(8, field);
    if (!taken.ok) return taken;
    let value = 0n;
    for (let index = 7; index >= 0; index -= 1) {
      value = (value << 8n) | BigInt(taken.value[index]);
    }
    return { ok: true, value };
  }

  u128(field: string): DecodeResult<bigint> {
    const taken = this.take(16, field);
    if (!taken.ok) return taken;
    let value = 0n;
    for (let index = 15; index >= 0; index -= 1) {
      value = (value << 8n) | BigInt(taken.value[index]);
    }
    return { ok: true, value };
  }

  lenPrefixed(max: number, field: string): DecodeResult<Uint8Array> {
    const length = this.u32('length');
    if (!length.ok) return length;
    if (length.value > max) {
      return {
        ok: false,
        error: { code: 'LimitExceeded', field, messageKey: 'inspect.error-limit' },
      };
    }
    return this.take(length.value, field);
  }

  finish(): DecodeResult<void> {
    const remaining = this.bytes.length - this.pos;
    return remaining === 0
      ? { ok: true, value: undefined }
      : { ok: false, error: { code: 'TrailingBytes', field: 'bytes', messageKey: 'inspect.error-trailing' } };
  }
}

class Writer {
  private readonly chunks: Uint8Array[] = [];

  u8(value: number): void {
    this.chunks.push(new Uint8Array([value & 0xff]));
  }

  u16(value: number): void {
    const out = new Uint8Array(2);
    new DataView(out.buffer).setUint16(0, value, true);
    this.chunks.push(out);
  }

  u32(value: number): void {
    const out = new Uint8Array(4);
    new DataView(out.buffer).setUint32(0, value, true);
    this.chunks.push(out);
  }

  u64(value: bigint): void {
    const out = new Uint8Array(8);
    let rest = value;
    for (let index = 0; index < 8; index += 1) {
      out[index] = Number(rest & 0xffn);
      rest >>= 8n;
    }
    this.chunks.push(out);
  }

  u128(value: bigint): void {
    const out = new Uint8Array(16);
    let rest = value;
    for (let index = 0; index < 16; index += 1) {
      out[index] = Number(rest & 0xffn);
      rest >>= 8n;
    }
    this.chunks.push(out);
  }

  raw(bytes: Uint8Array): void {
    this.chunks.push(bytes);
  }

  bytes(bytes: Uint8Array): void {
    this.u32(bytes.length);
    this.raw(bytes);
  }

  output(): Uint8Array {
    const total = this.chunks.reduce((sum, chunk) => sum + chunk.length, 0);
    const out = new Uint8Array(total);
    let pos = 0;
    for (const chunk of this.chunks) {
      out.set(chunk, pos);
      pos += chunk.length;
    }
    return out;
  }
}

export function encodeTransactionEnvelope(tx: Omit<TransactionEnvelope, 'canonical' | 'txidHex'>): Uint8Array {
  const writer = new Writer();
  writer.u16(tx.formatVersion);
  writer.u16(tx.chainId);
  writer.u8(tx.txType);
  writer.bytes(tx.senderPubkey);
  writer.u64(tx.nonce);
  writer.bytes(tx.payload);
  writer.bytes(tx.signature);
  return writer.output();
}

export function decodeTransactionEnvelope(bytes: Uint8Array): DecodeResult<TransactionEnvelope> {
  const reader = new Reader(bytes);
  const version = reader.u16('format_version');
  if (!version.ok) return version;
  if (version.value !== FORMAT_VERSION) {
    return {
      ok: false,
      error: { code: 'InvalidVersion', field: 'format_version', messageKey: 'inspect.error-invalid-version' },
    };
  }
  const chainId = reader.u16('chain_id');
  if (!chainId.ok) return chainId;
  const txType = reader.u8('tx_type');
  if (!txType.ok) return txType;
  const senderPubkey = reader.lenPrefixed(MAX_PUBKEY_LEN, 'sender_pubkey');
  if (!senderPubkey.ok) return senderPubkey;
  const nonce = reader.u64('nonce');
  if (!nonce.ok) return nonce;
  const payload = reader.lenPrefixed(MAX_PAYLOAD_LEN, 'payload');
  if (!payload.ok) return payload;
  const signature = reader.lenPrefixed(MAX_SIGNATURE_LEN, 'signature');
  if (!signature.ok) return signature;
  const finished = reader.finish();
  if (!finished.ok) return finished;

  const envelope: TransactionEnvelope = {
    formatVersion: version.value,
    chainId: chainId.value,
    txType: txType.value,
    senderPubkey: senderPubkey.value,
    nonce: nonce.value,
    payload: payload.value,
    signature: signature.value,
    canonical: bytes,
    txidHex: txidHex(bytes),
  };
  return { ok: true, value: envelope };
}

export function decodePayload(txType: number, bytes: Uint8Array): DecodeResult<DecodedPayload> {
  const reader = new Reader(bytes);
  const version = reader.u16('payload.format_version');
  if (!version.ok) return version;
  if (version.value !== FORMAT_VERSION) {
    return {
      ok: false,
      error: { code: 'InvalidVersion', field: 'payload.format_version', messageKey: 'inspect.error-invalid-version' },
    };
  }
  const tag = reader.u8('payload.tag');
  if (!tag.ok) return tag;
  if (tag.value !== txType) {
    return {
      ok: false,
      error: { code: 'PayloadTypeMismatch', field: 'payload.tag', messageKey: 'inspect.error-payload-mismatch' },
    };
  }

  let decoded: DecodeResult<DecodedPayload>;
  switch (tag.value) {
    case TX_TYPE_TRANSFER: {
      const to = reader.take(32, 'payload.to');
      if (!to.ok) return to;
      const amount = reader.u128('payload.amount');
      if (!amount.ok) return amount;
      decoded = { ok: true, value: { type: 'Transfer', toHex: bytesToHex(to.value), amount: amount.value } };
      break;
    }
    case TX_TYPE_CREATE: {
      const code = reader.lenPrefixed(MAX_CODE_LEN, 'payload.code');
      if (!code.ok) return code;
      decoded = { ok: true, value: { type: 'Create', codeHex: bytesToHex(code.value), codeLen: code.value.length } };
      break;
    }
    case TX_TYPE_CALL: {
      const contract = reader.take(32, 'payload.contract');
      if (!contract.ok) return contract;
      const input = reader.lenPrefixed(MAX_PAYLOAD_LEN, 'payload.input');
      if (!input.ok) return input;
      const gasLimit = reader.u64('payload.gas_limit');
      if (!gasLimit.ok) return gasLimit;
      decoded = {
        ok: true,
        value: {
          type: 'Call',
          contractHex: bytesToHex(contract.value),
          inputHex: bytesToHex(input.value),
          gasLimit: gasLimit.value,
        },
      };
      break;
    }
    case TX_TYPE_BLOB: {
      const data = reader.lenPrefixed(MAX_PAYLOAD_LEN, 'payload.data');
      if (!data.ok) return data;
      decoded = { ok: true, value: { type: 'Blob', dataHex: bytesToHex(data.value), dataLen: data.value.length } };
      break;
    }
    case TX_TYPE_STAKE_DEPOSIT:
    case TX_TYPE_STAKE_WITHDRAW: {
      const validator = reader.take(32, 'payload.validator');
      if (!validator.ok) return validator;
      const amount = reader.u128('payload.amount');
      if (!amount.ok) return amount;
      decoded = {
        ok: true,
        value:
          tag.value === TX_TYPE_STAKE_DEPOSIT
            ? { type: 'StakeDeposit', validatorHex: bytesToHex(validator.value), amount: amount.value }
            : { type: 'StakeWithdraw', validatorHex: bytesToHex(validator.value), amount: amount.value },
      };
      break;
    }
    default:
      return { ok: false, error: { code: 'InvalidTxType', field: 'payload.tag', messageKey: 'inspect.error-invalid-tag' } };
  }

  const finished = reader.finish();
  return finished.ok ? decoded : finished;
}

function checkShape(envelope: TransactionEnvelope, payload: DecodedPayload): DecodeResult<void> {
  if (!VALID_CHAIN_IDS.includes(envelope.chainId)) {
    return { ok: false, error: { code: 'InvalidChainId', field: 'chain_id', messageKey: 'inspect.error-invalid-chain' } };
  }
  if (!VALID_TX_TYPES.includes(envelope.txType)) {
    return { ok: false, error: { code: 'InvalidTxType', field: 'tx_type', messageKey: 'inspect.error-invalid-tag' } };
  }
  if (envelope.signature.length === 0 || envelope.signature.length > MAX_SIGNATURE_LEN) {
    return { ok: false, error: { code: 'ShapeError', field: 'signature', messageKey: 'inspect.error-shape' } };
  }
  if (envelope.senderPubkey.length === 0 || envelope.senderPubkey.length > MAX_PUBKEY_LEN) {
    return { ok: false, error: { code: 'ShapeError', field: 'sender_pubkey', messageKey: 'inspect.error-shape' } };
  }
  switch (payload.type) {
    case 'Transfer':
    case 'StakeDeposit':
    case 'StakeWithdraw':
      if (payload.amount === 0n) {
        return { ok: false, error: { code: 'ShapeError', field: 'payload.amount', messageKey: 'inspect.error-shape' } };
      }
      break;
    default:
      break;
  }
  if (payload.type === 'StakeDeposit' && payload.amount < MIN_STAKE_BASE_UNITS) {
    return { ok: false, error: { code: 'ShapeError', field: 'payload.amount', messageKey: 'inspect.error-shape' } };
  }
  return { ok: true, value: undefined };
}

function payloadTypeKey(txType: number): Key {
  switch (txType) {
    case TX_TYPE_TRANSFER:
      return 'inspect.type-transfer';
    case TX_TYPE_CREATE:
      return 'inspect.type-create';
    case TX_TYPE_CALL:
      return 'inspect.type-call';
    case TX_TYPE_BLOB:
      return 'inspect.type-blob';
    case TX_TYPE_STAKE_DEPOSIT:
      return 'inspect.type-stake-deposit';
    case TX_TYPE_STAKE_WITHDRAW:
      return 'inspect.type-stake-withdraw';
    default:
      return 'inspect.error-invalid-tag';
  }
}

function payloadFields(payload: DecodedPayload): DisplayField[] {
  switch (payload.type) {
    case 'Transfer':
      return [
        { labelKey: 'inspect.field-to', value: payload.toHex },
        { labelKey: 'inspect.field-amount', value: payload.amount.toString() },
      ];
    case 'Create':
      return [
        { labelKey: 'inspect.field-code-len', value: payload.codeLen.toString() },
        { labelKey: 'inspect.field-code', value: payload.codeHex },
      ];
    case 'Call':
      return [
        { labelKey: 'inspect.field-contract', value: payload.contractHex },
        { labelKey: 'inspect.field-input', value: payload.inputHex },
        { labelKey: 'inspect.field-gas-limit', value: payload.gasLimit.toString() },
      ];
    case 'Blob':
      return [
        { labelKey: 'inspect.field-code-len', value: payload.dataLen.toString() },
        { labelKey: 'inspect.field-data', value: payload.dataHex },
      ];
    case 'StakeDeposit':
    case 'StakeWithdraw':
      return [
        { labelKey: 'inspect.field-validator', value: payload.validatorHex },
        { labelKey: 'inspect.field-amount', value: payload.amount.toString() },
      ];
  }
}

export function decodeCanonicalTransaction(canonical: Uint8Array): DecodeResult<DecodedTransaction> {
  const envelope = decodeTransactionEnvelope(canonical);
  if (!envelope.ok) return envelope;
  const payload = decodePayload(envelope.value.txType, envelope.value.payload);
  if (!payload.ok) return payload;
  const shape = checkShape(envelope.value, payload.value);
  if (!shape.ok) return shape;
  return {
    ok: true,
    value: {
      ...envelope.value,
      decodedPayload: payload.value,
      payloadTypeKey: payloadTypeKey(envelope.value.txType),
      payloadFields: payloadFields(payload.value),
    },
  };
}

export function decodeCanonicalHex(input: string): DecodeResult<DecodedTransaction> {
  const bytes = hexToBytes(input);
  return bytes.ok ? decodeCanonicalTransaction(bytes.value) : bytes;
}

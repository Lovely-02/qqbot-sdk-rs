import { initLogging as nativeInitLogging } from '../native.js';
import { invalidInput } from './errors';
import type { DispatchErrorPolicy } from './events';

export type BotMode = 'public' | 'private' | 'webhook';
export type GuildMode = Exclude<BotMode, 'webhook'>;
export type EventTransport = 'websocket' | 'webhook';
export type GatewayOptions = Pick<BotOptions, 'intents' | 'shard' | 'reconnectDelayMs' | 'autoReconnect'>;

export interface BotOptions {
  appId: string;
  appSecret: string;
  mode?: BotMode;
  intents?: number | bigint;
  /** Custom endpoint. Authentication credentials are sent to this URL. */
  apiBaseUrl?: string;
  gatewayUrl?: string;
  requestTimeoutMs?: number;
  reconnectDelayMs?: number;
  autoReconnect?: boolean;
  sharded?: boolean;
  shardCount?: number;
  shard?: [number, number];
  dispatchErrorPolicy?: DispatchErrorPolicy;
}

export function validateIntents(intents: GatewayOptions['intents']): void {
  if (typeof intents === 'number' && (!Number.isInteger(intents) || intents < 0 || intents > 0xffffffff)) {
    throw invalidInput(new RangeError('Use bigint for intent masks beyond unsigned 32-bit integers'));
  }
  if (typeof intents === 'bigint' && (intents < 0n || intents > 0xffff_ffff_ffff_ffffn)) {
    throw invalidInput(new RangeError('Intents must fit an unsigned 64-bit integer'));
  }
}

export const Intents = Object.freeze({
  GUILDS: 1,
  GUILD_MEMBERS: 1 << 1,
  GUILD_MESSAGES: 1 << 9,
  GUILD_MESSAGE_REACTIONS: 1 << 10,
  DIRECT_MESSAGE: 1 << 12,
  GROUP_MEMBER_EVENT: 1 << 24,
  GROUP_AND_C2C_EVENT: 1 << 25,
  INTERACTION: 1 << 26,
  MESSAGE_AUDIT: 1 << 27,
  FORUMS_EVENT: 1 << 28,
  AUDIO_ACTION: 1 << 29,
  PUBLIC_GUILD_MESSAGES: 1 << 30,
  empty(): bigint {
    return 0n;
  },
  fromBits(bits: number | bigint): bigint {
    validateIntents(bits);
    return BigInt(bits);
  },
  bits(mask: number | bigint): bigint {
    return Intents.fromBits(mask);
  },
  insert(mask: number | bigint, bits: number | bigint): bigint {
    return Intents.fromBits(mask) | Intents.fromBits(bits);
  },
  contains(mask: number | bigint, bits: number | bigint): boolean {
    const subset = Intents.fromBits(bits);
    return (Intents.fromBits(mask) & subset) === subset;
  },
  forMode(mode: GuildMode, directMessage = false, groupAndC2c = false): number {
    if (mode !== 'public' && mode !== 'private') {
      throw invalidInput(new TypeError('Guild mode must be public or private'));
    }
    return (
      Intents.GUILDS |
      (mode === 'public' ? Intents.PUBLIC_GUILD_MESSAGES : Intents.GUILD_MESSAGES) |
      (directMessage ? Intents.DIRECT_MESSAGE : 0) |
      (groupAndC2c ? Intents.GROUP_AND_C2C_EVENT : 0)
    );
  },
});

export interface LogOptions {
  format?: 'pretty' | 'json';
  ansi?: boolean;
  level?: string;
  target?: { kind: 'stdout' | 'stderr' } | { kind: 'file_daily' | 'file_hourly'; path: string };
}

/** 保留返回的守卫以持续写入日志，结束时调用 close() 刷新缓冲区。 */
export function initLogging(options: LogOptions = {}) {
  return nativeInitLogging(options);
}

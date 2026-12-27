export {
  HttpClient,
  LogGuard,
  RateLimiter,
  WebhookVerifier,
  eventDisplayName,
  parsePayload,
  type HttpClientOptions,
} from '../native.js';
export type { ApiError, SdkError, SdkErrorKind } from './errors';
export type { BotApi, GatewayBotResponse, MediaTarget, SessionStartLimit } from './api';
export { AccessTokenManager } from './auth';
export { Bot, type CustomApi } from './bot';
export {
  Intents,
  initLogging,
  type BotMode,
  type BotOptions,
  type EventTransport,
  type GatewayOptions,
  type GuildMode,
  type LogOptions,
} from './config';
export { GatewayClient, GatewayShardManager, Webhook } from './gateway';

export { segment, type MessageSegment } from './segment';
export type { UploadSource } from './upload-source';
export {
  MessageCard,
  MessageRequest,
  MessageScene,
  imageUploadRequestFromBytes,
  type Channel,
  type Group,
  type Guild,
  type Message,
  type MessageResponse,
  type Target,
  type User,
} from './messages';

export { EventRouter } from './event-router';
export type {
  BotEvent,
  BotEvents,
  CustomEventModel,
  DispatchErrorPolicy,
  EventData,
  EventEnvelope,
  EventHandler,
  EventTargets,
  MessageEvent,
  ParsedEvent,
  Payload,
  RawEventListener,
  ReadyEventData,
} from './events';
export { OpCode, eventModelNames, opcodeFromU8 } from './event-models.generated';
export type * from './event-models.generated';
export type {
  UploadConfigFields as UploadConfig,
  UploadPartFields as UploadPart,
  UploadPrepareResponseFields as UploadPrepareResponse,
} from './event-models.generated';
export { eventTopics } from './event-topics';
export { createPoke, pokeEnvelope, type PokeNotice } from './poke';

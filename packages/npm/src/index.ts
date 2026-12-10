import { invalidInput, type SdkError } from './errors';
export type { SdkError, SdkErrorKind } from './errors';
import { createApi, type BotApi } from './api';
import { nativeUploadBuffer, parseMediaSource, readMaterialSource } from './upload-source';
export type { UploadSource } from './upload-source';
export type { BotApi, GatewayBotResponse, MediaTarget, SessionStartLimit } from './api';
import { segment, type MessageSegment } from './segment';
export { segment, type MessageSegment } from './segment';
import {
  HttpClient, NativeBot, WebhookVerifier, imageUploadRequestFromBytes as nativeImageUploadRequest,
  initLogging as nativeInitLogging,
} from '../native.js';
export { LogGuard, RateLimiter, WebhookVerifier, eventDisplayName, parsePayload } from '../native.js';
export { HttpClient } from '../native.js';
export type { HttpClientOptions } from '../native.js';
import { eventAliases, type SubscriptionEvents } from './event-topics';
import {
  eventModelNames, type EventModels, type EventOperations, type ImageUploadRequestFields, type MessageFields,
  type MessageRequestFields, type MessageSceneFields, type ReadyEventFields, type TuwenContentFields,
  type MessageCardFields,
} from './event-models.generated';
export { OpCode, eventModelNames, opcodeFromU8 } from './event-models.generated';
export type * from './event-models.generated';
export type {
  UploadConfigFields as UploadConfig,
  UploadPartFields as UploadPart,
  UploadPrepareResponseFields as UploadPrepareResponse,
} from './event-models.generated';
export { eventTopics } from './event-topics';

export type BotMode = 'public' | 'private' | 'webhook';
export type GuildMode = Exclude<BotMode, 'webhook'>;
export type EventTransport = 'websocket' | 'webhook';
export type GatewayOptions = Pick<BotOptions, 'intents' | 'shard' | 'reconnectDelayMs' | 'autoReconnect'>;

function validateIntents(intents: GatewayOptions['intents']): void {
  if (typeof intents === 'number' &&
      (!Number.isInteger(intents) || intents < 0 || intents > 0xffffffff)) {
    throw invalidInput(new RangeError('Use bigint for intent masks beyond unsigned 32-bit integers'));
  }
  if (typeof intents === 'bigint' && (intents < 0n || intents > 0xffff_ffff_ffff_ffffn)) {
    throw invalidInput(new RangeError('Intents must fit an unsigned 64-bit integer'));
  }
}

export type Payload = ReturnType<typeof import('../native.js').parsePayload>;

export function imageUploadRequestFromBytes(
  fileName: string, contentType: string, data: Buffer,
): ImageUploadRequestFields {
  return nativeImageUploadRequest(fileName, contentType, data);
}

export interface LogOptions {
  format?: 'pretty' | 'json';
  ansi?: boolean;
  level?: string;
  target?: { kind: 'stdout' | 'stderr' }
    | { kind: 'file_daily' | 'file_hourly'; path: string };
}

/** 保留返回的守卫以持续写入日志，结束时调用 close() 刷新缓冲区。 */
export function initLogging(options: LogOptions = {}) {
  return nativeInitLogging(options);
}

export interface BotOptions {
  appId: string;
  appSecret: string;
  mode?: BotMode;
  intents?: number | bigint;
  /** Custom endpoint. Authentication credentials are sent to this URL. */
  apiBaseUrl?: string;
  gatewayUrl?: string;
  requestTimeoutMs?: number;
  botQps?: number;
  reconnectDelayMs?: number;
  autoReconnect?: boolean;
  sharded?: boolean;
  shardCount?: number;
  shard?: [number, number];
  dispatchErrorPolicy?: DispatchErrorPolicy;
}
/** QQ MessageRequest 字段保留官方的下划线命名方式。 */
export type MessageRequest = MessageRequestFields;
export const MessageRequest = Object.freeze({
  text(content: string): MessageRequest {
    return { content };
  },
  fromSegments(segments: readonly (MessageSegment | string)[]): MessageRequest {
    return segment.build(segments);
  },
});
export type Message = string | MessageRequest | MessageSegment | readonly (MessageSegment | string)[];
export type MessageResponse = MessageFields;

export const MessageScene = Object.freeze({
  extension(scene: MessageSceneFields, key: string): string | undefined {
    for (const item of scene.ext ?? []) {
      const separator = item.indexOf('=');
      if (separator >= 0 && item.slice(0, separator) === key) return item.slice(separator + 1);
    }
  },
  msgIdx(scene: MessageSceneFields): string | undefined { return MessageScene.extension(scene, 'msg_idx'); },
  refMsgIdx(scene: MessageSceneFields): string | undefined { return MessageScene.extension(scene, 'ref_msg_idx'); },
  authToken(scene: MessageSceneFields): string | undefined { return MessageScene.extension(scene, 'auth_token'); },
});

export const MessageCard = Object.freeze({
  tuwen(content: TuwenContentFields): MessageCardFields {
    return { type: 'tuwen', content: { ...content } };
  },
});

/** QQ 平台返回的业务错误。 */
export interface ApiError extends SdkError {
  kind: 'api';
  apiCode: number | bigint;
  code: number | bigint;
  status: number;
  traceId: string | null;
  data: unknown;
}
export interface Target {
  id: string;
  send(message: Message): Promise<MessageResponse>;
  recall(messageId: string, hideTip?: boolean): Promise<void>;
}
export interface User extends Target {
  info(): ReturnType<BotApi['users']['get']>;
}
export interface Group extends Target {
  info(): ReturnType<BotApi['groups']['get']>;
  members(): ReturnType<BotApi['groups']['members']>;
  member(memberOpenid: string): ReturnType<BotApi['groups']['member']>;
}
export interface Channel extends Target {
  info(): ReturnType<BotApi['channels']['get']>;
}
export interface Guild {
  id: string;
  info(): ReturnType<BotApi['guilds']['get']>;
  channels(): ReturnType<BotApi['guilds']['channels']>;
}
export interface EventData extends Record<string, unknown> {
  id?: string;
  content?: string;
  group_openid?: string;
  channel_id?: string;
  guild_id?: string;
  author?: { user_openid?: string; [field: string]: unknown };
}
export type DispatchErrorPolicy = 'stop' | 'continue';

export interface EventEnvelope {
  id: string | null;
  name: string;
  /** 使用十进制字符串，避免跨越原生模块边界时丢失数值精度。 */
  sequence: string | null;
  data: EventData;
}

function normalizeWebhookNumbers(value: object): void {
  const fields = value as Record<string, unknown>;
  for (const key of Object.keys(fields)) {
    const entry = fields[key];
    if (Object.is(entry, -0)) fields[key] = 0;
    else if (entry !== null && typeof entry === 'object') normalizeWebhookNumbers(entry);
  }
}
export interface BotEvent extends EventEnvelope {
  readonly bot: Bot;
  parse<K extends string>(kind: K): Promise<ParsedEvent<K>>;
  parse<T>(model: CustomEventModel<T>): Promise<T>;
  /** 仅消息事件可以成功回复。 */
  reply: (message: Message) => Promise<MessageResponse>;
}

export interface EventTargets {
  channel(): Promise<Channel>;
  guild(): Promise<Guild>;
  direct(): Promise<Target>;
  group(): Promise<Group>;
  user(): Promise<User>;
  member(): Promise<ReturnType<Bot['groupMember']> | ReturnType<Bot['guildMember']>>;
  reply(message: Message): Promise<MessageResponse>;
  respond(body: Record<string, unknown>): Promise<unknown>;
}

export type ReadyEventData = ReadyEventFields;

export type ParsedEvent<K extends string> =
  (K extends keyof EventModels ? EventModels[K] : EventData) & {
    readonly context: K extends keyof EventOperations ? Pick<EventTargets, EventOperations[K]> : {};
  };
export interface MessageEvent extends BotEvent {
  reply(message: Message): Promise<MessageResponse>;
}
export interface BotEvents extends SubscriptionEvents {
  event: [BotEvent];
}
export const Intents = Object.freeze({
  GUILDS: 1, GUILD_MEMBERS: 1 << 1, GUILD_MESSAGES: 1 << 9,
  GUILD_MESSAGE_REACTIONS: 1 << 10, DIRECT_MESSAGE: 1 << 12,
  GROUP_MEMBER_EVENT: 1 << 24, GROUP_AND_C2C_EVENT: 1 << 25,
  INTERACTION: 1 << 26, MESSAGE_AUDIT: 1 << 27,
  FORUMS_EVENT: 1 << 28, AUDIO_ACTION: 1 << 29,
  PUBLIC_GUILD_MESSAGES: 1 << 30,
  empty(): bigint { return 0n; },
  fromBits(bits: number | bigint): bigint {
    validateIntents(bits);
    return BigInt(bits);
  },
  bits(mask: number | bigint): bigint { return Intents.fromBits(mask); },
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
    return Intents.GUILDS
      | (mode === 'public' ? Intents.PUBLIC_GUILD_MESSAGES : Intents.GUILD_MESSAGES)
      | (directMessage ? Intents.DIRECT_MESSAGE : 0)
      | (groupAndC2c ? Intents.GROUP_AND_C2C_EVENT : 0);
  },
});
type TargetKind = 'user' | 'group' | 'channel' | 'direct';

type Listener<T = BotEvent> = (event: T) => unknown;
export type RawEventListener = (envelope: EventEnvelope, bot: Bot) => unknown;
export interface EventHandler {
  handle(envelope: EventEnvelope, bot: Bot): unknown;
}

export interface CustomEventModel<T> {
  readonly names: readonly string[];
  parse(data: EventData, event: BotEvent): T | Promise<T>;
}
type Subscription = { name: string; listener: Listener; once: boolean; claimed: boolean };
let nextListenerId = 0;

export class EventRouter {
  #listeners = new Map<number, Subscription>();
  #handlers = new Map<number, { topics: readonly string[] | null; listener: Listener }>();

  constructor(readonly errorPolicy: DispatchErrorPolicy = 'stop') {}

  on<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  on(name: string, listener: Listener): number;
  on(name: string, listener: Listener): number {
    return this.#subscribe(name, listener, false);
  }
  once<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  once(name: string, listener: Listener): number;
  once(name: string, listener: Listener): number {
    return this.#subscribe(name, listener, true);
  }
  off(id: number): boolean {
    return this.#listeners.delete(id) || this.#handlers.delete(id);
  }

  onModel<K extends keyof EventModels>(kind: K, listener: Listener<ParsedEvent<K>>): number {
    if (!Object.hasOwn(eventModelNames, kind)) throw invalidInput(new TypeError(`Unknown event model: ${kind}`));
    if (typeof listener !== 'function') throw invalidInput(new TypeError('listener must be callable'));
    const id = ++nextListenerId;
    this.#handlers.set(id, {
      topics: eventModelNames[kind],
      listener: async (event) => listener(await event.parse(kind)),
    });
    return id;
  }

  onCustomModel<T>(model: CustomEventModel<T>, listener: Listener<T>): number {
    const names = [...model.names];
    if (!names.length || names.some((name) => typeof name !== 'string' || !name)) {
      throw invalidInput(new TypeError('Event model requires nonempty event names'));
    }
    if (typeof model.parse !== 'function' || typeof listener !== 'function') {
      throw invalidInput(new TypeError('Event model parser and listener must be callable'));
    }
    const id = ++nextListenerId;
    const registered = { names, parse: model.parse.bind(model) };
    this.#handlers.set(id, {
      topics: names,
      listener: async (event) => listener(await event.parse(registered)),
    });
    return id;
  }

  onRaw(listener: RawEventListener): number {
    if (typeof listener !== 'function') throw invalidInput(new TypeError('listener must be callable'));
    const id = ++nextListenerId;
    this.#handlers.set(id, {
      topics: null,
      listener: ({ id, name, sequence, data, bot }) =>
        listener({ id, name, sequence, data: structuredClone(data) }, bot),
    });
    return id;
  }

  addHandler(handler: EventHandler): number {
    return this.onRaw(handler.handle.bind(handler));
  }
  #subscribe(name: string, listener: Listener, once: boolean): number {
    if (typeof listener !== 'function') throw invalidInput(new TypeError('listener must be callable'));
    const id = ++nextListenerId;
    this.#listeners.set(id, { name, listener, once, claimed: false });
    return id;
  }
  dispatch(envelope: EventEnvelope, bot: Bot, policy = this.errorPolicy): Promise<void> {
    return bot.dispatch(envelope, policy, this);
  }

  /** @internal */
  async deliver(event: BotEvent, policy: DispatchErrorPolicy, extra?: EventRouter): Promise<void> {
    const route = extra ?? this;
    const handlers = [...route.#handlers.values()];
    const typed = handlers.filter(({ topics }) => topics?.includes(event.name));
    const raw = handlers.filter(({ topics }) => topics === null);
    const names = new Set(['event', event.name, ...eventAliases(event.name)]);
    let firstError: { cause: unknown } | undefined;
    const invoke = async (listener: Listener) => {
      try {
        await listener(event);
      } catch (cause) {
        if (policy === 'stop') throw cause;
        firstError ??= { cause };
      }
    };
    for (const { listener } of [...typed, ...raw]) await invoke(listener);
    const listeners = extra && extra !== this
      ? [...extra.#listeners, ...this.#listeners]
      : [...this.#listeners];
    for (const name of names) {
      for (const [id, subscription] of listeners) {
        if (subscription.name !== name || subscription.claimed) continue;
        if (subscription.once) {
          subscription.claimed = true;
          this.off(id);
          extra?.off(id);
        }
        await invoke(subscription.listener);
      }
    }
    if (firstError) throw firstError.cause;
  }
}

export class Bot {
  readonly eventRouter: EventRouter;

  #native: NativeBot;
  readonly api: BotApi;
  readonly auth: BotApi["auth"];
  #running?: Promise<void>;
  #stopped = false;
  #dispatchErrorPolicy: DispatchErrorPolicy;

  get mode(): BotMode { return this.#native.mode as BotMode; }
  get guildMode(): GuildMode | null {
    const mode = this.mode;
    return mode === 'webhook' ? null : mode;
  }
  get eventTransport(): EventTransport {
    return this.mode === 'webhook' ? 'webhook' : 'websocket';
  }
  get defaultIntents(): number { return this.#native.defaultIntents; }
  get gatewayIntents(): bigint { return this.#native.gatewayIntents; }

  gatewayShardCount(): Promise<number> {
    return this.#native.gatewayShardCount();
  }

  constructor(options: BotOptions) {
    validateIntents(options.intents);
    if (options.dispatchErrorPolicy !== undefined &&
        options.dispatchErrorPolicy !== 'stop' && options.dispatchErrorPolicy !== 'continue') {
      throw invalidInput(new TypeError('dispatchErrorPolicy must be stop or continue'));
    }
    this.#native = new NativeBot(options);
    this.#dispatchErrorPolicy = options.dispatchErrorPolicy ?? "stop";
    this.eventRouter = new EventRouter(this.#dispatchErrorPolicy);
    this.api = createApi(
      (operation, args) => this.#native.apiCall(operation, args),
      async (fileName, contentType, source) => {
        const data = nativeUploadBuffer(source, true) ?? await readMaterialSource(source);
        return this.#native.uploadMaterial(fileName, contentType, data);
      },
      {
        uploadMedia: async (target, fileType, source, sendMessage) => {
          const parsed = nativeUploadBuffer(source) ?? parseMediaSource(source);
          return typeof parsed === 'string'
            ? this.api.messages.uploadMediaUrl(target, fileType, parsed, sendMessage)
            : this.#native.uploadMedia(target, fileType, parsed, sendMessage);
        },
        sendMedia: async (target, fileType, source, message) => {
          const parsed = nativeUploadBuffer(source) ?? parseMediaSource(source);
          return typeof parsed === 'string'
            ? this.api.messages.sendMediaUrl(target, fileType, parsed, message)
            : this.#native.sendMedia(target, fileType, parsed, message);
        },
      },
    );
    this.auth = this.api.auth;
  }
  on<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  on(name: string, listener: Listener): number;
  on(name: string, listener: Listener): number { return this.eventRouter.on(name, listener); }
  once<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  once(name: string, listener: Listener): number;
  once(name: string, listener: Listener): number { return this.eventRouter.once(name, listener); }
  off(id: number): boolean { return this.eventRouter.off(id); }
  sendC2cMessage(userOpenid: string, message: Message): Promise<MessageResponse> {
    return this.api.messages.sendC2c(userOpenid, message);
  }
  sendGroupMessage(groupOpenid: string, message: Message): Promise<MessageResponse> {
    return this.api.messages.sendGroup(groupOpenid, message);
  }
  sendChannelMessage(channelId: string, message: Message): Promise<MessageResponse> {
    return this.api.messages.sendChannel(channelId, message);
  }
  gatewayUrl(): Promise<string> {
    return this.api.bot.gatewayUrl();
  }
  gatewayUrlBot(): Promise<string> {
    return this.api.bot.gatewayUrlBot();
  }
  gatewayBot(): ReturnType<BotApi['bot']['gatewayBot']> {
    return this.api.bot.gatewayBot();
  }
  user(id: string): User {
    return { ...this.#target('user', id), info: () => this.api.users.get(id) };
  }
  group(id: string): Group {
    const api = this.api.groups;
    return {
      ...this.#target('group', id),
      info: () => api.get(id),
      members: () => api.members(id),
      member: (memberOpenid) => api.member(id, memberOpenid),
    };
  }
  channel(id: string): Channel {
    return { ...this.#target('channel', id), info: () => this.api.channels.get(id) };
  }
  direct(id: string): Target { return this.#target('direct', id); }
  guild(id: string): Guild {
    return { id, info: () => this.api.guilds.get(id), channels: () => this.api.guilds.channels(id) };
  }
  groupMember(groupOpenid: string, memberOpenid: string) {
    return {
      group_openid: groupOpenid,
      member_openid: memberOpenid,
      info: () => this.api.groups.member(groupOpenid, memberOpenid),
    };
  }
  guildMember(guildId: string, userId: string) {
    return {
      guild_id: guildId,
      user_id: userId,
      info: () => this.api.guilds.member(guildId, userId),
    };
  }
  #target(kind: TargetKind, id: string): Target {
    return {
      id,
      send: (message) => this.#native.send(kind, id, message) as Promise<MessageResponse>,
      recall: async (messageId, hideTip = false) => {
        switch (kind) {
          case 'user': await this.api.messages.deleteC2c(id, messageId); break;
          case 'group': await this.api.messages.deleteGroup(id, messageId); break;
          case 'channel': await this.api.channels.recallMessage(id, messageId, hideTip); break;
          case 'direct': await this.api.messages.deleteDm(id, messageId, hideTip); break;
        }
      },
    };
  }
  /** 传入未经 JSON 解析的 HTTP 请求体及签名头；将返回值作为 JSON 响应。 */
  async handleWebhook(
    timestamp: string, signature: string, body: Buffer, router?: EventRouter,
  ): Promise<Record<string, unknown>> {
    const result = this.#native.webhook(timestamp, signature, body) as {
      response: Record<string, unknown>; event?: EventEnvelope;
    };
    if (result.event) {
      normalizeWebhookNumbers(result.event);
      await (router ? router.dispatch(result.event, this) : this.dispatch(result.event));
    }
    return result.response;
  }
  async dispatch(envelope: EventEnvelope, policy = this.#dispatchErrorPolicy, router?: EventRouter): Promise<void> {
    if (policy !== 'stop' && policy !== 'continue') {
      throw invalidInput(new TypeError('dispatch policy must be stop or continue'));
    }
    const bot = this;
    async function parse<K extends string>(kind: K): Promise<ParsedEvent<K>>;
    async function parse<T>(model: CustomEventModel<T>): Promise<T>;
    async function parse<K extends string, T>(kind: K | CustomEventModel<T>): Promise<ParsedEvent<K> | T> {
      if (typeof kind !== 'string') {
        if (!kind.names.includes(event.name)) {
          throw invalidInput(new TypeError(`Event ${event.name} does not match the custom model`));
        }
        return kind.parse(structuredClone(event.data), event);
      }
      const data = await bot.#native.apiCall('events.parse', [envelope, kind]);
      const invoke = (operation: string, input: Message | null = null) =>
        bot.#native.apiCall('events.context', [envelope, kind, operation, input]);
      const firstId = async (operation: string): Promise<string> => (await invoke(operation))[0];
      const context: EventTargets = {
        channel: async () => bot.channel(await firstId('channel')),
        guild: async () => bot.guild(await firstId('guild')),
        direct: async () => bot.direct(await firstId('direct')),
        group: async () => bot.group(await firstId('group')),
        user: async () => bot.user(await firstId('user')),
        member: async () => {
          const [parent, member] = await invoke('member') as [string, string];
          return kind.startsWith('GuildMember')
            ? bot.guildMember(parent, member)
            : bot.groupMember(parent, member);
        },
        reply: (message) => invoke('reply', message),
        respond: (body) => invoke('respond', body),
      };
      return Object.defineProperty(data, 'context', { value: context }) as ParsedEvent<K>;
    }
    const event: BotEvent = {
      ...envelope,
      get bot() { return bot; },
      parse,
      reply: (message) =>
        this.#native.apiCall('events.reply', [envelope, message]) as Promise<MessageResponse>,
    };
    Object.defineProperty(event, 'bot', { enumerable: false });
    await this.eventRouter.deliver(event, policy, router);
  }
  /** 停止时兑现 Promise，发生不可恢复的错误时拒绝 Promise；每个 Bot 实例只能启动一次。 */
  start(router?: EventRouter): Promise<void> {
    if (this.#stopped) return Promise.reject(new Error('Create a new Bot after stop'));
    if (this.#running) return this.#running;
    this.#running = this.#runGateway(this.#native, router);
    return this.#running;
  }

  #runGateway(native: NativeBot, router?: EventRouter): Promise<void> {
    return native.run(async (error, payload) => {
      if (error) throw error;
      const envelope = payload as EventEnvelope;
      await (router ? router.dispatch(envelope, this) : this.dispatch(envelope));
    });
  }

  /** @internal */
  forkGateway(sharded: boolean, count?: number, options?: GatewayOptions) {
    validateIntents(options?.intents);
    const gateway = this.#native.forkGateway(sharded, count, options);
    let running: Promise<void> | undefined;
    let stopped = false;
    return {
      shardCount: () => gateway.gatewayShardCount(),
      run: (router?: EventRouter) => {
        if (stopped) return Promise.reject(new Error('Gateway already stopped'));
        return running ??= this.#runGateway(gateway, router);
      },
      stop: async () => {
        stopped = true;
        gateway.stop();
        await running;
      },
    };
  }
  async stop(): Promise<void> {
    this.#stopped = true;
    this.#native.stop();
    await this.#running;
  }
}

/** 独立管理一组 Gateway 分片。 */
export class GatewayShardManager {
  private constructor(
    readonly bot: Bot, readonly shardCount: number,
    private readonly connection: { run(router?: EventRouter): Promise<void>; stop(): Promise<void> },
  ) {}

  static async create(
    options: BotOptions | Bot, count?: number, overrides?: GatewayOptions,
  ): Promise<GatewayShardManager> {
    if (options instanceof Bot) {
      const connection = options.forkGateway(true, count, overrides);
      return new GatewayShardManager(options, await connection.shardCount(), connection);
    }
    const bot = new Bot({ ...options, ...overrides, sharded: true, shardCount: count ?? options.shardCount });
    return new GatewayShardManager(bot, await bot.gatewayShardCount(), {
      run: (router) => bot.start(router), stop: () => bot.stop(),
    });
  }

  run(router?: EventRouter): Promise<void> { return this.connection.run(router); }
  stop(): Promise<void> { return this.connection.stop(); }
}

export class AccessTokenManager {
  readonly #auth: BotApi['auth'];

  constructor(
    options: Pick<BotOptions, 'appId' | 'appSecret' | 'apiBaseUrl' | 'requestTimeoutMs'>
      & { httpClient?: HttpClient },
  ) {
    const client = options.httpClient ?? new HttpClient({ timeoutMs: options.requestTimeoutMs });
    this.#auth = client.tokenManager(options.appId, options.appSecret, options.apiBaseUrl);
  }

  appId(): Promise<string> { return this.#auth.appId(); }
  token(): Promise<string> { return this.#auth.token(); }
  invalidate(): Promise<void> { return this.#auth.invalidate(); }
}

export class GatewayClient {
  readonly bot: Bot;
  readonly #connection: ReturnType<Bot['forkGateway']> | undefined;

  constructor(
    options: Omit<BotOptions, 'sharded' | 'shardCount'> | Bot,
    readonly router?: EventRouter, overrides?: GatewayOptions,
  ) {
    this.bot = options instanceof Bot
      ? options
      : new Bot({ ...options, ...overrides, sharded: false, shardCount: undefined });
    this.#connection = options instanceof Bot ? options.forkGateway(false, undefined, overrides) : undefined;
  }

  run(): Promise<void> { return this.#connection?.run(this.router) ?? this.bot.start(this.router); }
  stop(): Promise<void> { return this.#connection?.stop() ?? this.bot.stop(); }
}

export class Webhook {
  static acknowledgement(): { op: 12 } {
    return WebhookVerifier.acknowledgement();
  }

  static validationResponse(body: Buffer, secret: string): { plain_token: string; signature: string } {
    return WebhookVerifier.validationResponse(body, secret);
  }

  constructor(readonly verifier: WebhookVerifier) {}

  parse(timestamp: string, signature: string, body: Buffer) {
    return this.verifier.parse(timestamp, signature, body);
  }

  parseEnvelope(timestamp: string, signature: string, body: Buffer): EventEnvelope {
    return this.verifier.parseEnvelope(timestamp, signature, body) as EventEnvelope;
  }

  async dispatch(
    timestamp: string, signature: string, body: Buffer, router: EventRouter, bot: Bot,
  ): Promise<void> {
    if (bot.mode !== 'webhook') throw invalidInput(new TypeError('Webhook dispatch requires a Webhook bot'));
    await router.dispatch(this.parseEnvelope(timestamp, signature, body), bot);
  }
}

import { NativeBot } from '../native.js';
import { createApi, type BotApi } from './api';
import {
  validateIntents,
  type BotMode,
  type BotOptions,
  type EventTransport,
  type GatewayOptions,
  type GuildMode,
} from './config';
import { invalidInput } from './errors';
import { EventRouter, type Listener } from './event-router';
import {
  createBotEvent,
  normalizeWebhookNumbers,
  type BotEvents,
  type DispatchErrorPolicy,
  type EventEnvelope,
} from './events';
import type { Channel, Group, Guild, Message, MessageResponse, Target, User } from './messages';
import { nativeUploadBuffer, parseMediaSource, readMaterialSource } from './upload-source';

type TargetKind = 'user' | 'group' | 'channel' | 'direct';

export type CustomApi = (bot: Bot, input: unknown) => unknown;

export class Bot {
  readonly eventRouter: EventRouter;
  readonly #customApis = new Map<string, CustomApi>();

  readonly #appId: string;
  readonly #native: NativeBot;
  readonly api: BotApi;
  readonly auth: BotApi['auth'];
  #running?: Promise<void>;
  #stopped = false;
  readonly #dispatchErrorPolicy: DispatchErrorPolicy;

  get mode(): BotMode {
    return this.#native.mode as BotMode;
  }
  get guildMode(): GuildMode | null {
    const mode = this.mode;
    return mode === 'webhook' ? null : mode;
  }
  get eventTransport(): EventTransport {
    return this.mode === 'webhook' ? 'webhook' : 'websocket';
  }
  get defaultIntents(): number {
    return this.#native.defaultIntents;
  }
  get gatewayIntents(): bigint {
    return this.#native.gatewayIntents;
  }

  gatewayShardCount(): Promise<number> {
    return this.#native.gatewayShardCount();
  }

  constructor(options: BotOptions) {
    validateIntents(options.intents);
    if (
      options.dispatchErrorPolicy !== undefined &&
      options.dispatchErrorPolicy !== 'stop' &&
      options.dispatchErrorPolicy !== 'continue'
    ) {
      throw invalidInput(new TypeError('dispatchErrorPolicy must be stop or continue'));
    }
    this.#native = new NativeBot(options);
    this.#appId = options.appId;
    this.#dispatchErrorPolicy = options.dispatchErrorPolicy ?? 'stop';
    this.eventRouter = new EventRouter(this.#dispatchErrorPolicy);
    this.api = createApi(
      (operation, args) => this.#native.apiCall(operation, args),
      async (fileName, contentType, source) => {
        const data = nativeUploadBuffer(source) ?? (await readMaterialSource(source));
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

  async request(method: string, path: string, body?: unknown): Promise<unknown> {
    const args = body === undefined ? [method, path] : [method, path, body];
    return this.#native.apiCall('bot.request', args);
  }

  registerApi(name: string, handler: CustomApi): void {
    if (typeof name !== 'string' || typeof handler !== 'function') {
      throw invalidInput(new TypeError('Expected a custom API name and function'));
    }
    this.#customApis.set(name, handler);
  }

  unregisterApi(name: string): boolean {
    return this.#customApis.delete(name);
  }

  async callApi(name: string, input: unknown = null): Promise<unknown> {
    const handler = this.#customApis.get(name);
    if (!handler) throw invalidInput(new Error(`Unknown custom API: ${name}`));
    return handler(this, input);
  }

  on<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  on(name: string, listener: Listener): number;
  on(name: string, listener: Listener): number {
    return this.eventRouter.on(name, listener);
  }
  once<K extends keyof BotEvents>(name: K, listener: Listener<BotEvents[K][0]>): number;
  once(name: string, listener: Listener): number;
  once(name: string, listener: Listener): number {
    return this.eventRouter.once(name, listener);
  }
  off(id: number): boolean {
    return this.eventRouter.off(id);
  }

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

  #userAvatarUrl(openid: string, size = 640): string {
    return `https://q.qlogo.cn/qqapp/${encodeURIComponent(this.#appId)}/${encodeURIComponent(openid)}/${size}`;
  }

  user(id: string): User {
    return {
      ...this.#target('user', id),
      getAvatarUrl: (size) => this.#userAvatarUrl(id, size),
      info: () => this.api.users.get(id),
    };
  }
  group(id: string): Group {
    const api = this.api.groups;
    return {
      ...this.#target('group', id),
      info: () => api.get(id),
      botState: () => api.botState(id),
      announcement: {
        list: (cursor, limit) => api.announcementsPage(id, cursor, limit),
      },
      members: () => api.members(id),
      member: (memberOpenid) => api.member(id, memberOpenid),
    };
  }
  channel(id: string): Channel {
    return { ...this.#target('channel', id), info: () => this.api.channels.get(id) };
  }
  direct(id: string): Target {
    return this.#target('direct', id);
  }
  guild(id: string): Guild {
    return { id, info: () => this.api.guilds.get(id), channels: () => this.api.guilds.channels(id) };
  }
  groupMember(groupOpenid: string, memberOpenid: string) {
    return {
      group_openid: groupOpenid,
      member_openid: memberOpenid,
      /** 使用 member_openid 获取个人头像地址。 */
      getAvatarUrl: (size?: number) => this.#userAvatarUrl(memberOpenid, size),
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
          case 'user':
            await this.api.messages.deleteC2c(id, messageId);
            break;
          case 'group':
            await this.api.messages.deleteGroup(id, messageId);
            break;
          case 'channel':
            await this.api.channels.recallMessage(id, messageId, hideTip);
            break;
          case 'direct':
            await this.api.messages.deleteDm(id, messageId, hideTip);
            break;
        }
      },
    };
  }

  /** 传入未经 JSON 解析的 HTTP 请求体及签名头；将返回值作为 JSON 响应。 */
  async handleWebhook(
    timestamp: string,
    signature: string,
    body: Buffer,
    router?: EventRouter,
  ): Promise<Record<string, unknown>> {
    const result = this.#native.webhook(timestamp, signature, body) as {
      response: Record<string, unknown>;
      event?: EventEnvelope;
    };
    if (result.event) {
      normalizeWebhookNumbers(result.event);
      await (router ? router.dispatch(result.event, this) : this.dispatch(result.event));
    }
    return result.response;
  }

  async dispatch(
    envelope: EventEnvelope,
    policy = this.#dispatchErrorPolicy,
    router?: EventRouter,
  ): Promise<void> {
    if (policy !== 'stop' && policy !== 'continue') {
      throw invalidInput(new TypeError('dispatch policy must be stop or continue'));
    }
    const event = createBotEvent(this, this.#native, envelope);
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
        return (running ??= this.#runGateway(gateway, router));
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

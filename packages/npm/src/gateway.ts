import { WebhookVerifier } from '../native.js';
import { Bot } from './bot';
import type { BotOptions, GatewayOptions } from './config';
import { invalidInput } from './errors';
import type { EventRouter } from './event-router';
import type { EventEnvelope } from './events';

/** 独立管理一组 Gateway 分片。 */
export class GatewayShardManager {
  private constructor(
    readonly bot: Bot,
    readonly shardCount: number,
    private readonly connection: { run(router?: EventRouter): Promise<void>; stop(): Promise<void> },
  ) {}

  static async create(
    options: BotOptions | Bot,
    count?: number,
    overrides?: GatewayOptions,
  ): Promise<GatewayShardManager> {
    if (options instanceof Bot) {
      const connection = options.forkGateway(true, count, overrides);
      return new GatewayShardManager(options, await connection.shardCount(), connection);
    }
    const bot = new Bot({ ...options, ...overrides, sharded: true, shardCount: count ?? options.shardCount });
    return new GatewayShardManager(bot, await bot.gatewayShardCount(), {
      run: (router) => bot.start(router),
      stop: () => bot.stop(),
    });
  }

  run(router?: EventRouter): Promise<void> {
    return this.connection.run(router);
  }
  stop(): Promise<void> {
    return this.connection.stop();
  }
}

export class GatewayClient {
  readonly bot: Bot;
  readonly #connection: ReturnType<Bot['forkGateway']> | undefined;

  constructor(
    options: Omit<BotOptions, 'sharded' | 'shardCount'> | Bot,
    readonly router?: EventRouter,
    overrides?: GatewayOptions,
  ) {
    this.bot =
      options instanceof Bot
        ? options
        : new Bot({ ...options, ...overrides, sharded: false, shardCount: undefined });
    this.#connection = options instanceof Bot ? options.forkGateway(false, undefined, overrides) : undefined;
  }

  run(): Promise<void> {
    return this.#connection?.run(this.router) ?? this.bot.start(this.router);
  }
  stop(): Promise<void> {
    return this.#connection?.stop() ?? this.bot.stop();
  }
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
    timestamp: string,
    signature: string,
    body: Buffer,
    router: EventRouter,
    bot: Bot,
  ): Promise<void> {
    if (bot.mode !== 'webhook') throw invalidInput(new TypeError('Webhook dispatch requires a Webhook bot'));
    await router.dispatch(this.parseEnvelope(timestamp, signature, body), bot);
  }
}

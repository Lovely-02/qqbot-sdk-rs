import type { NativeBot } from '../native.js';
import type { Bot } from './bot';
import { invalidInput } from './errors';
import type { EventModels, EventOperations, ReadyEventFields } from './event-models.generated';
import type { SubscriptionEvents } from './event-topics';
import type { Channel, Group, Guild, Message, MessageResponse, Target, User } from './messages';

export type Payload = ReturnType<typeof import('../native.js').parsePayload>;

export interface EventData extends Record<string, unknown> {
  message_type?: number | null;
  nudge?: import('./event-models.generated').NudgeFields | null;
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

export interface BotEvent extends EventEnvelope {
  readonly avatar: string;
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

export type ParsedEvent<K extends string> = (K extends keyof EventModels ? EventModels[K] : EventData) & {
  readonly context: K extends keyof EventOperations ? Pick<EventTargets, EventOperations[K]> : {};
};
export interface MessageEvent extends BotEvent {
  reply(message: Message): Promise<MessageResponse>;
}
export interface BotEvents extends SubscriptionEvents {
  event: [BotEvent];
}

export type RawEventListener = (envelope: EventEnvelope, bot: Bot) => unknown;
export interface EventHandler {
  handle(envelope: EventEnvelope, bot: Bot): unknown;
}

export interface CustomEventModel<T> {
  readonly names: readonly string[];
  parse(data: EventData, event: BotEvent): T | Promise<T>;
}

export function normalizeWebhookNumbers(value: object): void {
  const fields = value as Record<string, unknown>;
  for (const key of Object.keys(fields)) {
    const entry = fields[key];
    if (Object.is(entry, -0)) fields[key] = 0;
    else if (entry !== null && typeof entry === 'object') normalizeWebhookNumbers(entry);
  }
}

function createEventTargets(
  bot: Bot,
  native: NativeBot,
  envelope: EventEnvelope,
  kind: string,
): EventTargets {
  const invoke = (operation: string, input: Message | null = null) =>
    native.apiCall('events.context', [envelope, kind, operation, input]);
  const firstId = async (operation: string): Promise<string> => (await invoke(operation))[0];
  return {
    channel: async () => bot.channel(await firstId('channel')),
    guild: async () => bot.guild(await firstId('guild')),
    direct: async () => bot.direct(await firstId('direct')),
    group: async () => bot.group(await firstId('group')),
    user: async () => bot.user(await firstId('user')),
    member: async () => {
      const [parent, member] = (await invoke('member')) as [string, string];
      return kind.startsWith('GuildMember')
        ? bot.guildMember(parent, member)
        : bot.groupMember(parent, member);
    },
    reply: (message) => invoke('reply', message),
    respond: (body) => invoke('respond', body),
  };
}

export function createBotEvent(bot: Bot, native: NativeBot, envelope: EventEnvelope): BotEvent {
  async function parse<K extends string>(kind: K): Promise<ParsedEvent<K>>;
  async function parse<T>(model: CustomEventModel<T>): Promise<T>;
  async function parse<K extends string, T>(kind: K | CustomEventModel<T>): Promise<ParsedEvent<K> | T> {
    if (typeof kind !== 'string') {
      if (!kind.names.includes(event.name)) {
        throw invalidInput(new TypeError(`Event ${event.name} does not match the custom model`));
      }
      return kind.parse(structuredClone(event.data), event);
    }
    const data = await native.apiCall('events.parse', [envelope, kind]);
    const context = createEventTargets(bot, native, envelope, kind);
    return Object.defineProperty(data, 'context', { value: context }) as ParsedEvent<K>;
  }

  const event: BotEvent = {
    ...envelope,
    get bot() {
      return bot;
    },
    get avatar() {
      const value = envelope.data?.author?.avatar;
      return typeof value === 'string' ? value : '';
    },
    parse,
    reply: (message) => native.apiCall('events.reply', [envelope, message]) as Promise<MessageResponse>,
  };
  Object.defineProperty(event, 'bot', { enumerable: false });
  return event;
}

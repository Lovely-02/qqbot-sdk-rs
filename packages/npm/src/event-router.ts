import { invalidInput } from './errors';
import { eventModelNames, type EventModels } from './event-models.generated';
import { subscriptionNames } from './event-topics';
import type {
  Bot,
  BotEvent,
  BotEvents,
  CustomEventModel,
  DispatchErrorPolicy,
  EventEnvelope,
  EventHandler,
  ParsedEvent,
  RawEventListener,
} from './index';

export type Listener<T = BotEvent> = (event: T) => unknown;

interface Subscription {
  id: number;
  name: string;
  listener: Listener;
  once: boolean;
  claimed: boolean;
}

let nextListenerId = 0;

export class EventRouter {
  #byId = new Map<number, Subscription>();
  #byName = new Map<string, Set<Subscription>>();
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
    const subscription = this.#byId.get(id);
    if (!subscription) return this.#handlers.delete(id);

    this.#byId.delete(id);
    const group = this.#byName.get(subscription.name)!;
    group.delete(subscription);
    if (group.size === 0) this.#byName.delete(subscription.name);
    return true;
  }

  onModel<K extends keyof EventModels>(kind: K, listener: Listener<ParsedEvent<K>>): number {
    if (!Object.hasOwn(eventModelNames, kind))
      throw invalidInput(new TypeError(`Unknown event model: ${kind}`));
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
    const subscription = { id, name, listener, once, claimed: false };
    let group = this.#byName.get(name);
    if (!group) {
      group = new Set();
      this.#byName.set(name, group);
    }
    group.add(subscription);
    this.#byId.set(id, subscription);
    return id;
  }

  #collect(name: string, snapshot: Subscription[]): void {
    const group = this.#byName.get(name);
    if (!group) return;
    for (const subscription of group) snapshot.push(subscription);
  }

  dispatch(envelope: EventEnvelope, bot: Bot, policy = this.errorPolicy): Promise<void> {
    return bot.dispatch(envelope, policy, this);
  }

  /** @internal */
  async deliver(event: BotEvent, policy: DispatchErrorPolicy, extra?: EventRouter): Promise<void> {
    const route = extra ?? this;
    const names = subscriptionNames(event.name, event.data?.message_type);
    const typed: Listener[] = [];
    const raw: Listener[] = [];
    for (const { topics, listener } of route.#handlers.values()) {
      if (topics === null) raw.push(listener);
      else if (topics.includes(event.name)) typed.push(listener);
    }

    let firstError: { cause: unknown } | undefined;
    const invoke = async (listener: Listener) => {
      try {
        await listener(event);
      } catch (cause) {
        if (policy === 'stop') throw cause;
        firstError ??= { cause };
      }
    };
    for (const listener of typed) await invoke(listener);
    for (const listener of raw) await invoke(listener);

    // 在模型和原始处理器执行后统一截取快照，命名回调中的增删仅影响后续分发。
    const listeners: Subscription[] = [];
    for (const name of names) {
      if (route !== this) route.#collect(name, listeners);
      this.#collect(name, listeners);
    }
    for (const subscription of listeners) {
      if (subscription.claimed) continue;
      if (subscription.once) {
        // 并发分发可能共享同一个 once 订阅，必须在 await 前认领。
        subscription.claimed = true;
        if (!this.off(subscription.id)) extra?.off(subscription.id);
      }
      await invoke(subscription.listener);
    }
    if (firstError) throw firstError.cause;
  }
}

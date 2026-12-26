import type { BotEvent, MessageEvent } from './index';
import { eventTopics } from './event-topics.generated';

export { eventTopics };

type Topics = typeof eventTopics;
type EventName = keyof Topics;
type Parents<T extends string> = T extends `${infer Head}.${infer Tail}`
  ? T | Head | `${Head}.${Parents<Tail>}`
  : T;
type CamelCase<T extends string> = T extends `${infer Head}_${infer Tail}`
  ? `${Lowercase<Head>}${Capitalize<CamelCase<Tail>>}`
  : Lowercase<T>;
type EventFor<T extends string> = T extends 'message' | `message.${string}` ? MessageEvent : BotEvent;
type TopicName = Parents<Topics[EventName]>;

export type SubscriptionEvents = {
  [Name in EventName]: [EventFor<Topics[Name]>];
} & {
  [Name in EventName as CamelCase<Name>]: [EventFor<Topics[Name]>];
} & {
  [Name in TopicName]: [EventFor<Name>];
};

export function camelAlias(name: string): string {
  return name.toLowerCase().replace(/_([a-z0-9])/g, (_, letter: string) => letter.toUpperCase());
}

type EventAlias = keyof SubscriptionEvents;
const noAliases: readonly EventAlias[] = Object.freeze([]);
const routes = new Map(
  Object.entries(eventTopics).map(([name, topic]) => {
    const aliases = [camelAlias(name)];
    let current: string = topic;
    while (true) {
      aliases.push(current);
      const separator = current.lastIndexOf('.');
      if (separator === -1) break;
      current = current.slice(0, separator);
    }
    return [
      name,
      {
        aliases: Object.freeze(aliases) as readonly EventAlias[],
        names: Object.freeze([...new Set(['event', name, ...aliases])]),
      },
    ];
  }),
);

export function eventAliases(name: string): readonly EventAlias[] {
  return routes.get(name)?.aliases ?? noAliases;
}

export function subscriptionNames(name: string, messageType?: number | null): readonly string[] {
  const names = routes.get(name)?.names ?? (name === 'event' ? ['event'] : ['event', name]);
  if (messageType !== 104) return names;
  switch (name) {
    case 'C2C_MESSAGE_CREATE':
      return [...names, 'FRIEND_POKE', ...eventAliases('FRIEND_POKE')];
    case 'GROUP_MESSAGE_CREATE':
    case 'GROUP_AT_MESSAGE_CREATE':
      return [...names, 'GROUP_POKE', ...eventAliases('GROUP_POKE')];
    default:
      return names;
  }
}

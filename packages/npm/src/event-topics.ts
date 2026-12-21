import type { BotEvent, MessageEvent } from './index';
import { eventTopics } from './event-topics.generated';

export { eventTopics };

type Topics = typeof eventTopics;
type OfficialName = keyof Topics;
type Parents<T extends string> = T extends `${infer Head}.${infer Tail}`
  ? T | Head | `${Head}.${Parents<Tail>}`
  : T;
type CamelCase<T extends string> = T extends `${infer Head}_${infer Tail}`
  ? `${Lowercase<Head>}${Capitalize<CamelCase<Tail>>}`
  : Lowercase<T>;
type EventFor<T extends string> = T extends 'message' | `message.${string}` ? MessageEvent : BotEvent;
type TopicName = Parents<Topics[OfficialName]>;

export type SubscriptionEvents = {
  [Name in OfficialName]: [EventFor<Topics[Name]>];
} & {
  [Name in OfficialName as CamelCase<Name>]: [EventFor<Topics[Name]>];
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

export function subscriptionNames(name: string): readonly string[] {
  return routes.get(name)?.names ?? (name === 'event' ? ['event'] : ['event', name]);
}

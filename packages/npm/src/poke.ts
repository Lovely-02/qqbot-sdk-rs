import type { Bot, EventEnvelope } from './index';

export type PokeNotice = {
  sub_type: 'poke';
  user_id: number;
  operator_id: number;
  target_id: number;
  action: string;
  suffix: string;
} & ({ notice_type: 'friend' } | { notice_type: 'group'; group_id: number });

interface PokeClient {
  pickFriend(userId: number): { poke(self?: boolean): Promise<boolean> };
  sendGroupPoke(groupId: number, userId: number): Promise<boolean>;
}

// 只复制通知字段，避免把带有客户端引用的 friend/group 对象传给绑定层。
export function pokeEnvelope(event: PokeNotice): EventEnvelope {
  const { notice_type, sub_type, user_id, operator_id, target_id, action, suffix } = event;
  return {
    id: null,
    sequence: null,
    name: event.notice_type === 'group' ? 'GROUP_POKE' : 'FRIEND_POKE',
    data: {
      post_type: 'notice',
      notice_type,
      sub_type,
      user_id,
      operator_id,
      target_id,
      action,
      suffix,
      ...(event.notice_type === 'group' ? { group_id: event.group_id } : {}),
    },
  };
}

export function createPoke(bot: Pick<Bot, 'dispatch'>, client: PokeClient) {
  return {
    dispatch: (event: PokeNotice) => bot.dispatch(pokeEnvelope(event)),
    sendFriendPoke: (userId: number, self = false) => client.pickFriend(userId).poke(self),
    sendGroupPoke: (groupId: number, userId: number) => client.sendGroupPoke(groupId, userId),
  };
}

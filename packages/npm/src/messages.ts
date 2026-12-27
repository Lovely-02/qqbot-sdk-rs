import { imageUploadRequestFromBytes as nativeImageUploadRequest } from '../native.js';
import type { BotApi } from './api';
import type {
  ImageUploadRequestFields,
  MessageCardFields,
  MessageFields,
  MessageRequestFields,
  MessageSceneFields,
  TuwenContentFields,
} from './event-models.generated';
import { segment, type MessageSegment } from './segment';

export function imageUploadRequestFromBytes(
  fileName: string,
  contentType: string,
  data: Buffer,
): ImageUploadRequestFields {
  return nativeImageUploadRequest(fileName, contentType, data);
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
  msgIdx(scene: MessageSceneFields): string | undefined {
    return MessageScene.extension(scene, 'msg_idx');
  },
  refMsgIdx(scene: MessageSceneFields): string | undefined {
    return MessageScene.extension(scene, 'ref_msg_idx');
  },
  authToken(scene: MessageSceneFields): string | undefined {
    return MessageScene.extension(scene, 'auth_token');
  },
});

export const MessageCard = Object.freeze({
  tuwen(content: TuwenContentFields): MessageCardFields {
    return { type: 'tuwen', content: { ...content } };
  },
});

export interface Target {
  id: string;
  send(message: Message): Promise<MessageResponse>;
  recall(messageId: string, hideTip?: boolean): Promise<void>;
}
export interface User extends Target {
  /** 按 AppID 和用户 OpenID 拼接头像地址，默认尺寸 640。 */
  getAvatarUrl(size?: number): string;
  info(): ReturnType<BotApi['users']['get']>;
}
export interface Group extends Target {
  info(): ReturnType<BotApi['groups']['get']>;
  botState(): ReturnType<BotApi['groups']['botState']>;
  readonly announcement: {
    list(cursor?: string | null, limit?: number | null): ReturnType<BotApi['groups']['announcementsPage']>;
  };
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

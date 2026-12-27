import { buildMessage } from '../native.js';
import type { MessageRequest } from './messages';

/** A JSON object using the official QQ field names. */
type JsonObject = Record<string, unknown>;

export interface MessageSegment {
  readonly __qqbot_segment: string;
  readonly value?: unknown;
}

export const segment = {
  build(segments: readonly (MessageSegment | string)[]): MessageRequest {
    return buildMessage([...segments]) as MessageRequest;
  },
  text(value: string): MessageSegment {
    return { __qqbot_segment: 'text', value: value };
  },
  /** Send a complete JSON object without merging it with other segments. */
  raw(body: JsonObject): MessageSegment {
    return { __qqbot_segment: 'raw', value: body };
  },
  at(user_id: string): MessageSegment {
    return { __qqbot_segment: 'at', value: user_id };
  },
  at_all(): MessageSegment {
    return { __qqbot_segment: 'at_all' };
  },
  at_user(user_openid: string): MessageSegment {
    return { __qqbot_segment: 'at_user', value: user_openid };
  },
  at_everyone(): MessageSegment {
    return { __qqbot_segment: 'at_everyone' };
  },
  cmd_enter(text: string): MessageSegment {
    return { __qqbot_segment: 'cmd_enter', value: text };
  },
  cmd_input(text: string, show: string | null = null, reference = false): MessageSegment {
    return { __qqbot_segment: 'cmd_input', value: [text, show, reference] };
  },
  group_at_all(): MessageSegment {
    return { __qqbot_segment: 'group_at_all' };
  },
  card(value: JsonObject): MessageSegment {
    return { __qqbot_segment: 'card', value: value };
  },
  face(id: number): MessageSegment {
    return { __qqbot_segment: 'face', value: id };
  },
  image(source: string | URL): MessageSegment {
    return { __qqbot_segment: 'image', value: typeof source === 'string' ? source : source.href };
  },
  image_bytes(data: Uint8Array): MessageSegment {
    return { __qqbot_segment: 'image_bytes', value: new Uint8Array(data) };
  },
  video(source: string | URL): MessageSegment {
    return { __qqbot_segment: 'video', value: typeof source === 'string' ? source : source.href };
  },
  video_bytes(data: Uint8Array): MessageSegment {
    return { __qqbot_segment: 'video_bytes', value: new Uint8Array(data) };
  },
  audio(source: string | URL): MessageSegment {
    return { __qqbot_segment: 'audio', value: typeof source === 'string' ? source : source.href };
  },
  audio_bytes(data: Uint8Array): MessageSegment {
    return { __qqbot_segment: 'audio_bytes', value: new Uint8Array(data) };
  },
  file(source: string | URL): MessageSegment {
    return { __qqbot_segment: 'file', value: typeof source === 'string' ? source : source.href };
  },
  file_bytes(data: Uint8Array): MessageSegment {
    return { __qqbot_segment: 'file_bytes', value: new Uint8Array(data) };
  },
  markdown(content: string): MessageSegment {
    return { __qqbot_segment: 'markdown', value: content };
  },
  /** 构造带数字模板 ID 和参数的 Markdown 消息。 */
  markdown_template(template_id: number, params: readonly JsonObject[]): MessageSegment {
    return { __qqbot_segment: 'markdown_template', value: [template_id, params] };
  },
  markdown_value(value: JsonObject): MessageSegment {
    return { __qqbot_segment: 'markdown_value', value: value };
  },
  input_notify(input_type: number, input_second: number): MessageSegment {
    return { __qqbot_segment: 'input_notify', value: [input_type, input_second] };
  },
  suggest_prompt(text: string): MessageSegment {
    return { __qqbot_segment: 'suggest_prompt', value: text };
  },
  keyboard(id: string): MessageSegment {
    return { __qqbot_segment: 'keyboard', value: id };
  },
  keyboard_content(content: JsonObject): MessageSegment {
    return { __qqbot_segment: 'keyboard_content', value: content };
  },
  button(data: JsonObject): MessageSegment {
    return { __qqbot_segment: 'button', value: data };
  },
  link(channel_id: string): MessageSegment {
    return { __qqbot_segment: 'link', value: channel_id };
  },
  reply(message_id: string): MessageSegment {
    return { __qqbot_segment: 'reply', value: message_id };
  },
  reply_to(message_id: string): MessageSegment {
    return { __qqbot_segment: 'reply_to', value: message_id };
  },
  reply_event(event_id: string): MessageSegment {
    return { __qqbot_segment: 'reply_event', value: event_id };
  },
  ark(template_id: number, kv: readonly JsonObject[]): MessageSegment {
    return { __qqbot_segment: 'ark', value: [template_id, kv] };
  },
  embed(title: string, prompt: string, thumbnail: JsonObject, fields: readonly JsonObject[]): MessageSegment {
    return { __qqbot_segment: 'embed', value: [title, prompt, thumbnail, fields] };
  },
  embed_value(value: JsonObject): MessageSegment {
    return { __qqbot_segment: 'embed_value', value: value };
  },
  media(value: JsonObject): MessageSegment {
    return { __qqbot_segment: 'media', value: value };
  },
};

export type SdkErrorKind =
  | 'http'
  | 'serialization'
  | 'api'
  | 'auth'
  | 'websocket'
  | 'invalid_signature'
  | 'invalid_input'
  | 'rate_limited'
  | 'logging'
  | 'timeout';

export interface SdkError extends Error {
  kind: SdkErrorKind;
}

export function classifyError(error: Error, kind: SdkErrorKind): SdkError {
  return Object.assign(error, { kind });
}

export function invalidInput(error: Error): SdkError {
  return classifyError(error, 'invalid_input');
}

/** QQ 平台返回的业务错误。 */
export interface ApiError extends SdkError {
  kind: 'api';
  apiCode: number | bigint;
  code: number | bigint;
  status: number;
  traceId: string | null;
  data: unknown;
}

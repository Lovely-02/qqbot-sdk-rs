import { classifyError, invalidInput } from './errors';
import { Buffer } from 'node:buffer';

export type UploadSource = Buffer | string | URL;

export function parseMediaSource(source: UploadSource): Buffer | string {
  if (source instanceof URL && source.protocol === 'file:') {
    return source.href;
  }
  if (typeof source === 'string' && /^file:\/\//i.test(source)) {
    return source;
  }
  const parsed = parseUploadSource(source);
  return parsed instanceof URL ? parsed.href : parsed;
}

function parseUploadSource(source: UploadSource): Buffer | URL {
  if (Buffer.isBuffer(source)) {
    // Snapshot the bytes before an asynchronous consumer can observe mutations.
    return Buffer.from(source);
  }
  if (source instanceof URL || (typeof source === 'string' && /^https?:\/\//i.test(source))) {
    const url = new URL(source);
    if (url.protocol !== 'http:' && url.protocol !== 'https:') {
      throw invalidInput(new TypeError('Upload URL must use HTTP or HTTPS'));
    }
    return url;
  }
  if (typeof source !== 'string') {
    throw invalidInput(new TypeError('Upload source must be a Buffer, Base64 string or HTTP(S) URL'));
  }

  return decodeBase64(source);
}

export async function readMaterialSource(source: UploadSource): Promise<Buffer> {
  const parsed = parseUploadSource(source);
  return parsed instanceof URL ? downloadMaterial(parsed) : parsed;
}

// The native methods take their own snapshot synchronously.
export function nativeUploadBuffer(source: UploadSource): Buffer | undefined {
  if (Buffer.isBuffer(source)) {
    return source;
  }
}

function decodeBase64(source: string): Buffer {
  const base64 = source
    .trim()
    .replace(/^data:[\w.+-]+\/[\w.+-]+;base64,/i, '')
    .replace(/[\t\n\r ]/g, '');
  const bytes = Buffer.from(base64, 'base64');
  const encoded = bytes.toString('base64');
  if (base64 !== encoded && base64 !== encoded.replace(/=+$/, '')) {
    throw invalidInput(new TypeError('Invalid Base64 upload data'));
  }
  return bytes;
}

async function downloadMaterial(url: URL): Promise<Buffer> {
  const response = await fetch(url, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok || !response.body) {
    await response.body?.cancel();
    throw classifyError(new Error(`Material download failed (HTTP ${response.status})`), 'http');
  }

  return Buffer.from(await response.arrayBuffer());
}

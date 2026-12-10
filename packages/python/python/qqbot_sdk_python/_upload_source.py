"""Decode inline media while retaining URL uploads."""

import base64
import binascii
import re

from ._errors import invalid_input

_DATA_URL_PREFIX = re.compile(r"^data:[\w.+-]+/[\w.+-]+;base64,", re.ASCII | re.IGNORECASE)
_MEDIA_URL_PREFIX = re.compile(r"^(https?|file)://", re.IGNORECASE)
_BASE64_WHITESPACE = str.maketrans("", "", "\t\n\r ")


def parse_media_source(source: bytes | str) -> bytes | str:
    if not isinstance(source, str):
        return source
    if scheme := _MEDIA_URL_PREFIX.match(source):
        return scheme[0].lower() + source[scheme.end():]
    encoded = _DATA_URL_PREFIX.sub("", source.strip()).translate(_BASE64_WHITESPACE)
    try:
        decoded = base64.b64decode(encoded + "=" * (-len(encoded) % 4), validate=True)
    except (binascii.Error, ValueError) as error:
        raise invalid_input(ValueError("Invalid Base64 upload data")) from error
    canonical = base64.b64encode(decoded).decode("ascii")
    if not decoded or encoded not in (canonical, canonical.rstrip("=")):
        raise invalid_input(ValueError("Invalid Base64 upload data"))
    return decoded

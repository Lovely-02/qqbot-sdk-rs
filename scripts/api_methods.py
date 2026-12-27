"""Parse shared API signatures once for all three bindings."""

import re
from dataclasses import dataclass
from pathlib import Path
from typing import NamedTuple

response_models = (
    "Channel",
    "Group",
    "GroupAnnouncementPage",
    "GroupBotState",
    "Guild",
    "ImageUploadPreparation",
    "MaterialImage",
    "MaterialImagePage",
    "Media",
    "Message",
    "StreamMessageResponse",
    "User",
)
request_models = (
    "ImageUploadRequest",
    "ImageUploadCompletion",
    "MediaUploadRequest",
    "StreamMessageRequest",
)
api_models = (*response_models, *request_models)


class Types(NamedTuple):
    ts: str
    python: str


def fields(model: str) -> Types:
    return Types(f"{model}Fields", f"{model}Fields")


PARAM_TYPES = {
    "&str": Types("string", "str"),
    "bool": Types("boolean", "bool"),
    "u8": Types("number", "int"),
    "u16": Types("number", "int"),
    "u32": Types("number", "int"),
    "u64": Types("number | bigint", "int"),
    "&Value": Types("Record<string, unknown>", "dict[str, Any]"),
    "MediaTarget<'_>": Types("MediaTarget", "MediaTarget"),
    "impl Into<Sendable>": Types("Message", "Message"),
    **{f"&{model}": fields(model) for model in request_models},
}

# The native upload callbacks accept binary data separately from JSON arguments.
BINARY_BINDINGS = {
    "materials.upload": ("uploadMaterial", "self._client._upload_material"),
    "messages.uploadMedia": ("media.uploadMedia", "self._upload_media"),
    "messages.sendMedia": ("media.sendMedia", "self._send_media"),
}
RESULT_OVERRIDES = {
    "groups.botState": "GroupBotState",
    "groups.uploadPrepare": "UploadPrepareResponse",
    "users.uploadPrepare": "UploadPrepareResponse",
}
GROUPS = {
    "channel": "channels",
    "group": "groups",
    "guild": "guilds",
    "user": "users",
    "interaction": "interactions",
    "material": "materials",
    "panel": "panels",
    "mod": "messages",
    "media": "messages",
}


@dataclass(frozen=True)
class Parameter:
    name: str
    kind: str
    types: Types
    optional: bool = False

    def ts(self) -> str:
        name = self.name + ("?" if self.optional else "")
        return f"{name}: {self.types.ts}" + (" | null" if self.optional else "")

    def python(self) -> str:
        return f"{self.name}: {self.types.python}" + (" | None = None" if self.optional else "")


@dataclass(frozen=True)
class Method:
    group: str
    name: str
    params: tuple[Parameter, ...]
    result: Types
    rust_result: str = ""
    client_call: str = ""

    @property
    def camel(self) -> str:
        return camel_case(self.name)

    @property
    def operation(self) -> str:
        return f"{self.group}.{self.camel}"

    @property
    def binary(self) -> tuple[str, str] | None:
        return BINARY_BINDINGS.get(self.operation.removesuffix("Bytes"))

    def python_call(self) -> str:
        args = [p.name for p in self.params]
        if self.binary:
            return f"{self.binary[1]}({', '.join(args)})"
        args.insert(0, f'"{self.operation}"')
        return f"self._client._call({', '.join(args)})"


def camel_case(name: str) -> str:
    return re.sub(r"_([a-z])", lambda m: m[1].upper(), name)


def parameter(operation: str, name: str, kind: str) -> Parameter:
    if kind in {"&[u8]", "Bytes"} and operation.removesuffix("Bytes") in BINARY_BINDINGS:
        ts = "Buffer" if kind == "Bytes" else "UploadSource"
        py = "bytes" if kind == "Bytes" or operation.startswith("materials.") else "bytes | str"
        return Parameter("source", kind, Types(ts, py))
    optional = kind.startswith("Option<") and kind.endswith(">")
    inner = kind[7:-1] if optional else kind
    types = PARAM_TYPES.get(inner.replace("crate::models::", ""))
    if types is None or (optional and inner not in {"&str", "bool", "u8", "u16", "u32", "u64"}):
        raise ValueError(f"{operation}: unsupported parameter {name}: {kind}")
    return Parameter(name, inner, types, optional)


def result_types(operation: str, kind: str) -> Types:
    if kind == "()":
        return Types("void", "None")
    if kind == "Value":
        model = RESULT_OVERRIDES.get(operation)
        return fields(model) if model else Types("any", "Any")
    many = kind.startswith("Vec<") and kind.endswith(">")
    model = (kind[4:-1] if many else kind).removeprefix("crate::models::")
    if model not in response_models:
        raise ValueError(f"{operation}: unsupported return type {kind}")
    item = fields(model)
    return Types(f"{item.ts}[]", f"builtins.list[{item.python}]") if many else item


def parse_method(group: str, name: str, signature: str, result: str) -> Method:
    operation = f"{group}.{camel_case(name)}"
    parts = [part.strip() for part in signature.rstrip().removesuffix(",").split(",")]
    if parts[0] != "&self":
        raise ValueError(f"{operation}: expected &self")
    params = []
    for part in parts[1:]:
        key, _, kind = part.partition(":")
        param = parameter(operation, key.strip(), kind.strip())
        if params and params[-1].optional and not param.optional:
            raise ValueError(f"{operation}: required parameter after optional parameter")
        params.append(param)
    method = Method(group, name, tuple(params), result_types(operation, result), result)
    if method.binary:
        expected = "Bytes" if name.endswith("_bytes") else "&[u8]"
        if len(params) < 3 or params[2].kind != expected:
            raise ValueError(f"{operation}: binary binding does not match signature")
    if sum(p.kind == "impl Into<Sendable>" for p in params) > 1:
        raise ValueError(f"{operation}: multiple message arguments are unsupported")
    return method


def read_methods(core: Path) -> list[Method]:
    methods = []
    signature = re.compile(r"pub\s+async\s+fn\s+(\w+)\s*\(([^()]*)\)\s*->\s*Result<([^{};]+?)>\s*\{")
    for path in sorted(core.rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        matches = signature.findall(source)
        if [name for name, _, _ in matches] != re.findall(r"pub\s+async\s+fn\s+(\w+)", source):
            raise ValueError(f"Unsupported public API signature in {path}")
        group = GROUPS.get(path.stem, path.stem)
        for name, args, result in matches:
            methods.append(parse_method(group, name, args, result.strip()))
    # These operations belong to the client and its token manager in Rust.
    string = Types("string", "str")
    gateway = Types("GatewayBotResponse", "GatewayBotResponse")
    for group, name, call, result in [
        ("bot", "gateway_url", "client.gateway_url().await?", string),
        ("bot", "gateway_url_bot", "client.gateway_url_bot().await?", string),
        ("bot", "gateway_bot", "client.gateway_bot().await?", gateway),
        ("auth", "token", "client.auth().token().await?", string),
        ("auth", "invalidate", "client.auth().invalidate().await", Types("void", "None")),
        ("auth", "app_id", "client.auth().app_id()", string),
    ]:
        methods.append(Method(group, name, (), result, client_call=call))
    if len({m.operation for m in methods}) != len(methods):
        raise ValueError("Duplicate binding operation")
    return methods

"""Generate wire event models from the Rust structs used by binding_event."""

import json
import keyword
import re


def read_event_models(path):
    """Read the dispatch table shared with the Rust bindings."""
    table = re.search(
        r"^event_models!\s*\{(.*?)^\}", path.read_text(encoding="utf-8"), re.MULTILINE | re.DOTALL
    )
    if table is None:
        raise ValueError(f"Missing event_models! table in {path}")
    models = {}
    for line in table[1].strip().splitlines():
        row = re.fullmatch(r"(\w+)\s*=>\s*\[([\w,\s]*)\],?", line.strip())
        if not row:
            raise ValueError(f"Unsupported event binding in {path}: {line}")
        name, methods = row.groups()
        operations = re.findall(r"\w+", methods)
        if name in models or len(operations) != len(set(operations)):
            raise ValueError(f"Duplicate model or operation for {name} in {path}")
        models[name] = operations
    return models


def event_models(source_root, response_models):
    event_sources = {
        path.stem: path.read_text(encoding="utf-8") for path in (source_root / "events").glob("*.rs")
    }
    sources = [
        *event_sources.values(),
        (source_root / "models.rs").read_text(encoding="utf-8"),
        (source_root / "api" / "material.rs").read_text(encoding="utf-8"),
        (source_root / "api" / "message" / "media.rs").read_text(encoding="utf-8"),
    ]
    structs = {
        match[1]: match[2]
        for source in sources
        for match in re.finditer(r"^pub struct (\w+)\s*\{\n(.*?)^\}", source, re.MULTILINE | re.DOTALL)
    }
    guild_models = {
        model: {"guild": "GuildEvent", "channel": "ChannelEvent", "guild_member": "GuildMemberEvent"}[kind]
        for kind, model in re.findall(r"define_(\w+)_event!\((\w+),", event_sources["guild"])
    }
    notification_models = {
        model: data
        for data, body in re.findall(
            r"^events!\((\w+);(.*?)^\);", event_sources["notifications"], re.MULTILINE | re.DOTALL
        )
        for model in re.findall(r"^\s*(\w+)\s*=>", body, re.MULTILINE)
    }
    operations = read_event_models(source_root / "binding_event" / "models.rs")
    names = operations.keys()
    declared = (
        {
            name
            for source in event_sources.values()
            for name in re.findall(r"^impl Event for (\w+) \{", source, re.MULTILINE)
        }
        | guild_models.keys()
        | notification_models.keys()
    )
    if names != declared:
        raise ValueError(f"Rust event model mismatch: {sorted(declared.symmetric_difference(names))}")
    for source in event_sources.values():
        for name, body in re.findall(r"^impl (\w+) \{\n(.*?)^\}", source, re.MULTILINE | re.DOTALL):
            if name in declared:
                methods = set(re.findall(r"^    pub (?:async )?fn (\w+)\(", body, re.MULTILINE))
                difference = methods ^ set(operations[name])
                if difference:
                    raise ValueError(f"Event context methods differ for {name}: {sorted(difference)}")
    by_kind = {name: guild_models.get(name, notification_models.get(name, name)) for name in names}
    topics = {
        name: re.findall(r'"([^"]+)"', aliases) if aliases else [primary]
        for source in event_sources.values()
        for name, primary, aliases in re.findall(
            r'^impl Event for (\w+) \{\s*const NAME:[^=]+ = "([^"]+)";'
            r"(?:\s*const NAMES:[^=]+ = &\[([^\]]+)\];)?",
            source,
            re.MULTILINE,
        )
    }
    for name, topic in re.findall(
        r'define_\w+_event!\((\w+),\s*"([^"]+)"\)', event_sources["guild"]
    ) + re.findall(r'\b(\w+)\s*=>\s*"([^"]+)"', event_sources["notifications"]):
        topics[name] = [topic]
    if topics.keys() != by_kind.keys():
        raise ValueError(f"Missing event topics: {sorted(by_kind.keys() - topics.keys())}")

    field_pattern = re.compile(
        r"((?:^    (?://[^\n]*|#\[[^\n]*\])\n)*)^    pub (?:r#)?(\w+): ([^\n]+),$",
        re.MULTILINE,
    )
    used = {}

    def model(name):
        if name in used:
            return
        fields = used[name] = []
        for attrs, key, kind in field_pattern.findall(structs[name]):
            if "serde(flatten)" in attrs:
                if kind != "Value":
                    model(kind)
                    fields.extend(used[kind])
                continue
            if "serde(skip)" in attrs:
                continue
            rename = re.search(r'rename = "(\w+)"', attrs)
            optional = kind.startswith("Option<") or "serde(default" in attrs
            ts, py = field_type(kind)
            if 'deserialize_with = "optional_id"' in attrs:
                ts, py = "string | number | null", "str | int | None"
            if 'deserialize_with = "deserialize_u64_string"' in attrs:
                ts, py = "number | bigint | string", "int | str"
            fields.append((rename[1] if rename else key, optional, ts, py))

    def field_type(kind):
        if kind.startswith("Option<"):
            ts, py = field_type(kind[7:-1])
            return f"{ts} | null", f"{py} | None"
        if kind.startswith("Vec<"):
            ts, py = field_type(kind[4:-1])
            return f"Array<{ts}>", f"list[{py}]"
        array = re.fullmatch(r"\[(\w+); (\d+)\]", kind)
        if array:
            ts, py = field_type(array[1])
            return "[" + ", ".join([ts] * int(array[2])) + "]", f"list[{py}]"
        if kind in structs:
            model(kind)
            return f"{kind}Fields", f"{kind}Fields"
        if kind == "String":
            return "string", "str"
        if kind == "bool":
            return "boolean", "bool"
        if kind in {"i64", "u64"}:
            return "number | bigint", "int"
        if re.fullmatch(r"[ui]\d+", kind):
            return "number", "int"
        return "unknown", "Any"

    for name in [*by_kind.values(), *response_models]:
        model(name)

    ts = ["// Generated by scripts/generate-api.py from Rust event models."]
    py = [
        "# Generated by scripts/generate-api.py from Rust event models.",
        "from __future__ import annotations",
        "",
        "from enum import IntEnum",
        "from typing import TYPE_CHECKING, Any, Callable, Literal, Protocol, TypedDict, TypeVar, overload",
        "",
        "if TYPE_CHECKING:",
        "    from .bot import CustomEventModel, MessageEventData, ParsedEvent, ReadyEventData",
    ]
    opcode_source = (source_root / "events" / "opcode.rs").read_text(encoding="utf-8")
    opcode_body = re.search(r"pub enum OpCode \{(.*?)^\}", opcode_source, re.MULTILINE | re.DOTALL)[1]
    opcodes = re.findall(r"^    (\w+) = (\d+),$", opcode_body, re.MULTILINE)
    ts += ["", "export const OpCode = Object.freeze({"]
    ts += [f"  {name}: {value}," for name, value in opcodes]
    ts += [
        "} as const);",
        "export type OpCode = (typeof OpCode)[keyof typeof OpCode];",
        "",
        "const opCodes = new Set<number>(Object.values(OpCode));",
        "export function opcodeFromU8(value: number): OpCode | undefined {",
        "  return opCodes.has(value) ? value as OpCode : undefined;",
        "}",
    ]
    py += ["", "", "class OpCode(IntEnum):"]
    for name, value in opcodes:
        constant = re.sub(r"(?<=[a-z])(?=[A-Z])", "_", name).upper()
        py.append(f"    {constant} = {value}")
    py += [
        "",
        "    @classmethod",
        "    def from_u8(cls, value: int) -> OpCode | None:",
        "        try:",
        "            return cls(value)",
        "        except ValueError:",
        "            return None",
        "",
        "",
        "class Payload(TypedDict):",
        "    id: str | None",
        "    op: int",
        "    d: Any",
        "    s: str | None",
        "    t: str | None",
    ]
    for name, fields in sorted(used.items()):
        ts += ["", f"export interface {name}Fields extends Record<string, unknown> {{"]
        ts += [f"  {key}{'?' if optional else ''}: {typ};" for key, optional, typ, _ in fields]
        ts += ["}"]
        # Keep these declarations importable on Python 3.10 without typing_extensions.
        required = [(key, typ) for key, optional, _, typ in fields if not optional]
        optional = [(key, typ) for key, opt, _, typ in fields if opt]
        # Python 关键字（如 nudge.from）只能用函数式 TypedDict 保留原始键名。
        if not required and any(keyword.iskeyword(key) for key, _ in optional):
            entries = ", ".join(f"{key!r}: {typ!r}" for key, typ in optional)
            py += ["", "", f"{name}Fields = TypedDict('{name}Fields', {{{entries}}}, total=False)"]
            continue
        base = "TypedDict"
        if required:
            base = f"_{name}Required"
            py += ["", "", f"class {base}(TypedDict):"]
            py += [f"    {key}: {typ}" for key, typ in required]
        py += ["", "", f"class {name}Fields({base}, total=False):"]
        py += [f"    {key}: {typ}" for key, typ in optional] or ["    pass"]

    ts += ["", "export interface EventModels {"]
    ts += [f"  {kind}: {name}Fields;" for kind, name in by_kind.items()]
    ts += ["}"]
    ts += ["", "export interface EventOperations {"]
    for name, methods in operations.items():
        if methods:
            ts += [f"  {name}: " + " | ".join(json.dumps(method) for method in methods) + ";"]
    ts += ["}", "", "export const eventModelNames = {"]
    ts += [f"  {kind}: {json.dumps(topics[kind])}," for kind in by_kind]
    ts += ["} as const satisfies Record<keyof EventModels, readonly string[]>;"]
    py += ["", "", "EVENT_MODEL_NAMES: dict[str, tuple[str, ...]] = {"]
    py += [f"    {kind!r}: {tuple(topics[kind])!r}," for kind in by_kind]
    py += ["}"]
    py += ["", "", '_CustomFields = TypeVar("_CustomFields")', "", "", "class ParseEvent(Protocol):"]
    registration = ["", "", "class RegisterEventModel(Protocol):"]
    for name in sorted(set(by_kind.values())):
        kinds = ", ".join(f'"{kind}"' for kind, model_name in by_kind.items() if model_name == name)
        parsed = (
            "ReadyEventData"
            if name == "ReadyEvent"
            else "MessageEventData"
            if name
            in {
                "MessageCreateEvent",
                "DirectMessageCreate",
                "C2cMessageReceive",
                "GroupAtMessageCreate",
                "GroupMessageCreate",
            }
            else "ParsedEvent"
        )
        py += [
            "    @overload",
            f"    async def __call__(self, kind: Literal[{kinds}]) -> {parsed}[{name}Fields]: ...",
        ]
        registration += [
            "    @overload",
            (
                f"    def __call__(self, kind: Literal[{kinds}], listener: "
                f"Callable[[{parsed}[{name}Fields]], object]) -> int: ..."
            ),
        ]
    py += [
        "    @overload",
        "    async def __call__(self, kind: str) -> ParsedEvent[Any]: ...",
        "    @overload",
        "    async def __call__(self, kind: CustomEventModel[_CustomFields]) -> _CustomFields: ...",
    ]
    py += registration + [
        "    @overload",
        "    def __call__(self, kind: str, listener: Callable[[ParsedEvent[Any]], object]) -> int: ...",
    ]
    return "\n".join(ts) + "\n", "\n".join(py) + "\n"

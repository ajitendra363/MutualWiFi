#!/usr/bin/env python3
"""Zero-dependency validator for Mutual Wi-Fi Phase 2 protocol artifacts."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SCHEMAS_DIR = ROOT / "schemas"
FIXTURES_DIR = ROOT / "fixtures"
OPENAPI_PATH = ROOT / "openapi.json"


def load_json(path: Path) -> dict:
    with path.open("r", encoding="utf-8") as fh:
        data = json.load(fh)
    if not isinstance(data, dict):
        raise ValueError(f"{path}: root must be a JSON object")
    return data


def resolve_pointer(doc: dict, pointer: str) -> object:
    if not pointer.startswith("#/"):
        raise ValueError(f"Unsupported external $ref: {pointer}")
    cur: object = doc
    for raw_part in pointer[2:].split("/"):
        part = raw_part.replace("~1", "/").replace("~0", "~")
        if isinstance(cur, dict) and part in cur:
            cur = cur[part]
        else:
            raise ValueError(f"Unresolved $ref target: {pointer}")
    return cur


def collect_refs(obj: object, out: list[str]) -> None:
    if isinstance(obj, dict):
        if "$ref" in obj and isinstance(obj["$ref"], str):
            out.append(obj["$ref"])
        for val in obj.values():
            collect_refs(val, out)
    elif isinstance(obj, list):
        for item in obj:
            collect_refs(item, out)


def validate_openapi() -> None:
    doc = load_json(OPENAPI_PATH)
    for key in ("openapi", "info", "paths", "components"):
        if key not in doc:
            raise ValueError(f"openapi.json missing required key: {key}")
    if not str(doc["openapi"]).startswith("3.1"):
        raise ValueError(f"Expected OpenAPI 3.1.x, got {doc['openapi']}")

    # Ensure owner-only admin routes are never exposed on the peer LAN API.
    forbidden_lan_patterns = ("/approve", "/reject", "/devices")
    for path in doc["paths"]:
        for forbidden in forbidden_lan_patterns:
            if forbidden in path:
                raise ValueError(f"Owner-only route leaked into LAN OpenAPI spec: {path}")

    # Ensure operationIds are unique.
    op_ids: set[str] = set()
    for path, methods in doc["paths"].items():
        for method, op in methods.items():
            if method in ("get", "post", "put", "patch", "delete"):
                op_id = op.get("operationId")
                if not op_id:
                    raise ValueError(f"Missing operationId on {method.upper()} {path}")
                if op_id in op_ids:
                    raise ValueError(f"Duplicate operationId: {op_id}")
                op_ids.add(op_id)

    # Validate all internal $ref pointers.
    refs: list[str] = []
    collect_refs(doc, refs)
    for ref in refs:
        resolve_pointer(doc, ref)

    print(f"OK openapi.json ({len(doc['paths'])} paths, {len(op_ids)} operations, {len(refs)} refs)")


def validate_schemas() -> None:
    schema_files = sorted(SCHEMAS_DIR.glob("*.schema.json"))
    if not schema_files:
        raise ValueError("No schema files found in protocol/schemas/")

    for path in schema_files:
        schema = load_json(path)
        for key in ("$schema", "$id", "title", "type"):
            if key not in schema:
                raise ValueError(f"{path.name} missing required key: {key}")
        refs: list[str] = []
        collect_refs(schema, refs)
        for ref in refs:
            resolve_pointer(schema, ref)

    # Check audit event schema excludes every forbidden sensitive field.
    audit_schema = load_json(SCHEMAS_DIR / "audit-event.schema.json")
    api_vectors = load_json(FIXTURES_DIR / "api-vectors.json")
    audit_props = set(audit_schema.get("properties", {}).keys())
    forbidden = set(api_vectors.get("audit_forbidden_fields", []))
    leaked = audit_props & forbidden
    if leaked:
        raise ValueError(f"Forbidden sensitive fields present in audit-event.schema.json: {sorted(leaked)}")

    print(f"OK schemas ({len(schema_files)} schema files validated)")


def validate_fixtures() -> None:
    fixture_files = sorted(FIXTURES_DIR.glob("*.json"))
    if not fixture_files:
        raise ValueError("No fixture files found in protocol/fixtures/")

    for path in fixture_files:
        load_json(path)

    # Validate path vectors structure.
    pv = load_json(FIXTURES_DIR / "path-vectors.json")
    if not pv.get("valid") or not pv.get("invalid"):
        raise ValueError("path-vectors.json must define non-empty valid and invalid arrays")

    # Sanity-check error envelope fixtures match canonical codes from error.schema.json.
    err_schema = load_json(SCHEMAS_DIR / "error.schema.json")
    allowed_codes = set(err_schema["properties"]["error"]["properties"]["code"]["enum"])
    api_vectors = load_json(FIXTURES_DIR / "api-vectors.json")
    for name, obj in api_vectors.items():
        if isinstance(obj, dict) and "error" in obj:
            code = obj["error"]["code"]
            if code not in allowed_codes:
                raise ValueError(f"{name}: unknown error code {code}")

    # Sanity-check audit fixture uses only allowed properties.
    audit_schema = load_json(SCHEMAS_DIR / "audit-event.schema.json")
    allowed_audit_props = set(audit_schema["properties"].keys())
    sample_audit = api_vectors["audit_event_valid"]
    extra = set(sample_audit.keys()) - allowed_audit_props
    if extra:
        raise ValueError(f"audit_event_valid has unexpected fields: {sorted(extra)}")

    # Sanity-check QR payload fixture patterns.
    qr_schema = load_json(SCHEMAS_DIR / "qr-payload.schema.json")
    qr = api_vectors["qr_payload_valid"]
    for field in ("fp", "code"):
        pattern = qr_schema["properties"][field]["pattern"]
        if not re.match(pattern, qr[field]):
            raise ValueError(f"qr_payload_valid.{field} does not match schema pattern {pattern}")

    print(f"OK fixtures ({len(fixture_files)} fixture files validated)")


def main() -> int:
    try:
        validate_openapi()
        validate_schemas()
        validate_fixtures()
    except Exception as exc:  # noqa: BLE001
        print(f"FAIL protocol validation: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

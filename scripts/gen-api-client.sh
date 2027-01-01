#!/usr/bin/env bash
# Verifies (and in --check mode fails on drift of) crates/api-client against api/openapi.json.
# Note: crates/api-client currently uses hand-written DTOs verified against api/openapi.json
# rather than progenitor (see crates/api-client/README.md for the OpenAPI 3.1 / offline rationale).
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ "${1:-}" != "" && "${1:-}" != "--check" ]]; then
  echo "Usage: $0 [--check]" >&2
  exit 2
fi

python3 - <<'PY'
import json
import pathlib
import re

spec = json.loads(pathlib.Path("api/openapi.json").read_text())
schemas = spec["components"]["schemas"]
paths = spec["paths"]

def schema_ref_name(node):
    if not isinstance(node, dict):
        return None
    ref = node.get("$ref")
    if ref and ref.startswith("#/components/schemas/"):
        return ref.split("/")[-1]
    if node.get("type") == "array" and isinstance(node.get("items"), dict):
        inner = schema_ref_name(node["items"])
        if inner:
            return f"[{inner}]"
    variants = node.get("oneOf", [])
    if len(variants) == 2 and {"type": "null"} in variants:
        inner = next(variant for variant in variants if variant != {"type": "null"})
        if name := schema_ref_name(inner):
            return f"{name}?"
    return None

def check_path(
    path,
    method,
    expected_query_params=None,
    expected_request_schema=None,
    expected_response_schema=None,
):
    assert path in paths, f"Missing path in api/openapi.json: {path}"
    op = paths[path].get(method)
    assert op is not None, f"Missing method {method.upper()} on {path}"
    if expected_query_params is not None:
        actual = {
            p["name"]
            for p in op.get("parameters", [])
            if p.get("in") == "query"
        }
        missing = set(expected_query_params) - actual
        assert not missing, f"{method.upper()} {path} missing query params in OpenAPI: {sorted(missing)}"
    if expected_request_schema is not None:
        req_schema = (
            op.get("requestBody", {})
            .get("content", {})
            .get("application/json", {})
            .get("schema", {})
        )
        actual_req = schema_ref_name(req_schema)
        assert actual_req == expected_request_schema, (
            f"{method.upper()} {path} request schema mismatch: expected {expected_request_schema}, got {actual_req}"
        )
    if expected_response_schema is not None:
        responses = op.get("responses", {})
        ok_resp = responses.get("200") or responses.get("201") or responses.get("202") or {}
        if expected_response_schema == "":
            assert responses.get("202") is not None or responses.get("204") is not None, (
                f"{method.upper()} {path} expected empty 202/204 response, got {sorted(responses.keys())}"
            )
        else:
            resp_schema = (
                ok_resp.get("content", {})
                .get("application/json", {})
                .get("schema", {})
            )
            actual_resp = schema_ref_name(resp_schema)
            assert actual_resp == expected_response_schema, (
                f"{method.upper()} {path} response schema mismatch: expected {expected_response_schema}, got {actual_resp}"
            )

def rust_struct_fields(rs_path, struct_name):
    text = pathlib.Path(rs_path).read_text()
    m = re.search(rf"pub struct {struct_name}\s*\{{(.*?)\n\}}", text, re.S)
    assert m, f"Struct {struct_name} not found in {rs_path}"
    body = m.group(1)
    fields = {}
    attrs = []
    in_attr = False
    attr_buf = []
    field_buf = []
    for line in body.splitlines():
        s = line.strip()
        if not s or s.startswith("//"):
            continue
        if in_attr:
            attr_buf.append(s)
            if "]" in s:
                attrs.append(" ".join(attr_buf))
                attr_buf = []
                in_attr = False
            continue
        if s.startswith("#["):
            if "]" in s:
                attrs.append(s)
            else:
                in_attr = True
                attr_buf = [s]
            continue
        field_buf.append(s)
        joined = " ".join(field_buf)
        if joined.endswith(","):
            fm = re.match(r"pub\s+([a-zA-Z0-9_]+)\s*:\s*(.+),$", joined)
            assert fm, f"Could not parse field in {struct_name} ({rs_path}): {joined}"
            rust_name = fm.group(1)
            rust_type = re.sub(r"\s+", "", fm.group(2))
            attr_text = " ".join(attrs)
            rm = re.search(r'rename\s*=\s*"([^"]+)"', attr_text)
            json_name = rm.group(1) if rm else rust_name
            has_default = bool(re.search(r"\bdefault\b", attr_text))
            fields[json_name] = (rust_type, has_default)
            attrs = []
            field_buf = []
    return fields

def unwrap_option(rust_type):
    is_opt = False
    cur = rust_type
    while cur.startswith("Option<") and cur.endswith(">"):
        is_opt = True
        cur = cur[7:-1]
    return is_opt, cur

def unwrap_openapi_nullable(node):
    if "oneOf" in node:
        non_null = [x for x in node["oneOf"] if x != {"type": "null"}]
        is_null = len(non_null) < len(node["oneOf"])
        if len(non_null) == 1:
            return is_null, non_null[0]
    t = node.get("type")
    if isinstance(t, list):
        is_null = "null" in t
        non_null = [x for x in t if x != "null"]
        copy = dict(node)
        copy["type"] = non_null[0] if len(non_null) == 1 else non_null
        return is_null, copy
    return False, node

def check_type_compat(rust_type, oa_node, rust_to_schema):
    _, inner = unwrap_option(rust_type)
    if "$ref" in oa_node:
        ref = oa_node["$ref"].split("/")[-1]
        if rust_to_schema.get(inner, inner) == ref:
            return True
        ref_schema = schemas.get(ref, {})
        if inner == "String" and ref_schema.get("type") == "string":
            return True
        return False
    t = oa_node.get("type")
    fmt = oa_node.get("format")
    if t == "string":
        if fmt == "uuid":
            return inner in ("Uuid", "String")
        if fmt == "date":
            return inner == "NaiveDate"
        if fmt == "date-time":
            return inner == "DateTime<Utc>"
        if inner in ("String", "Decimal"):
            return True
        return schemas.get(rust_to_schema.get(inner, ""), {}).get("type") == "string"
    if t == "boolean":
        return inner == "bool"
    if t == "integer":
        if fmt == "int32":
            return inner in ("i32", "i64", "u32")
        if fmt == "int64":
            return inner in ("i64", "u64")
        return inner in ("i32", "i64", "u32", "u64", "isize", "usize")
    if t == "number":
        return inner in ("f32", "f64", "Decimal")
    if t == "array":
        if not (inner.startswith("Vec<") and inner.endswith(">")):
            return False
        elem = inner[4:-1]
        return check_type_compat(elem, oa_node.get("items", {}), rust_to_schema)
    if t == "object":
        return (
            inner.startswith("BTreeMap<")
            or inner.startswith("HashMap<")
            or inner == "serde_json::Value"
        )
    return True

def collect_schema_props(schema_obj):
    if "allOf" in schema_obj:
        props = {}
        required = set()
        for part in schema_obj["allOf"]:
            if "$ref" in part:
                ref_name = part["$ref"].split("/")[-1]
                assert ref_name in schemas, f"Missing referenced schema in allOf: {ref_name}"
                part_props, part_req = collect_schema_props(schemas[ref_name])
            else:
                part_props, part_req = collect_schema_props(part)
            props.update(part_props)
            required.update(part_req)
        return props, required
    return schema_obj.get("properties", {}), set(schema_obj.get("required", []))

def check_schema_fields(rs_path, struct_name, schema_name, rust_to_schema):
    assert schema_name in schemas, f"Missing schema in api/openapi.json: {schema_name}"
    schema_obj = schemas[schema_name]
    props, required_props = collect_schema_props(schema_obj)
    schema_props = set(props.keys())
    fields = rust_struct_fields(rs_path, struct_name)
    rust_fields = set(fields.keys())
    extra = rust_fields - schema_props
    missing = schema_props - rust_fields
    assert not extra, f"{struct_name} has fields not in {schema_name}: {sorted(extra)}"
    assert not missing, f"{struct_name} is missing fields from {schema_name}: {sorted(missing)}"

    for prop_name, oa_node in props.items():
        rust_type, has_default = fields[prop_name]
        is_opt, _ = unwrap_option(rust_type)
        oa_nullable, oa_base = unwrap_openapi_nullable(oa_node)
        is_req = prop_name in required_props
        if not is_req:
            assert is_opt or has_default, (
                f"{struct_name}.{prop_name} is optional in {schema_name} so Rust type "
                f"'{rust_type}' must be Option<...> or use #[serde(default)]"
            )
        if oa_nullable:
            assert is_opt, (
                f"{struct_name}.{prop_name} is nullable in {schema_name} so Rust type "
                f"'{rust_type}' must be Option<...>"
            )
        if is_opt and is_req and not oa_nullable:
            raise AssertionError(
                f"{struct_name}.{prop_name} is Option<...> in Rust but required and non-nullable in {schema_name}"
            )
        assert check_type_compat(rust_type, oa_base, rust_to_schema), (
            f"{struct_name}.{prop_name} type mismatch: Rust '{rust_type}' vs OpenAPI {oa_node}"
        )

def check_symbol(rs_path, pattern, label):
    text = pathlib.Path(rs_path).read_text()
    assert re.search(pattern, text, re.M), f"Missing {label} in {rs_path}"

endpoints = [
    # Demand forecasts
    ("/api/v1/mrp/forecasts", "get", None, None, "[MrpForecast]"),
    ("/api/v1/mrp/forecasts", "post", None, "MrpForecastInput", "[MrpForecast]"),
    ("/api/v1/mrp/forecasts/{id}", "put", None, "MrpForecastUpdate", "MrpForecast"),
    # Auth / meta
    ("/api/v1/auth/providers", "get", None, None, "[PublicProvider]"),
    ("/api/v1/meta/environment", "get", None, None, "EnvironmentInfo"),
    ("/api/v1/setup/status", "get", None, None, "SetupStatus"),
    ("/api/v1/setup/bootstrap", "post", None, "BootstrapRequest", "BootstrapResult"),
    ("/api/v1/me", "get", None, None, "Me"),
    ("/api/v1/me/preferences", "get", None, None, "UserPreferences"),
    ("/api/v1/me/preferences", "put", None, "UserPreferences", "UserPreferences"),
    ("/api/v1/me/editor-drafts/{kind}/{id}", "get", None, None, "EditorDraft?"),
    ("/api/v1/me/editor-drafts/{kind}/{id}", "put", None, "SaveEditorDraft", ""),
    ("/api/v1/me/editor-drafts/{kind}/{id}/{revision}", "delete", None, None, ""),
    ("/api/v1/kb/entries/{id}", "put", ["expected_updated_at"], "EntryInput", "Entry"),
    # Products
    (
        "/api/v1/products",
        "get",
        ["q", "code", "active", "family_id", "product_type", "sort", "limit", "offset"],
        None,
        "ProductPage",
    ),
    ("/api/v1/products", "post", None, "ProductInput", "Product"),
    ("/api/v1/products/{id}", "get", None, None, "Product"),
    ("/api/v1/products/{id}", "put", None, "ProductInput", "Product"),
    # Customers
    (
        "/api/v1/customers",
        "get",
        ["q", "sort", "active", "country_code", "limit", "offset"],
        None,
        "CustomerPage",
    ),
    ("/api/v1/customers", "post", None, "CustomerInput", "Customer"),
    ("/api/v1/customers/{id}", "get", None, None, "Customer"),
    ("/api/v1/customers/{id}", "put", None, "CustomerInput", "Customer"),
    # Sales (quotations & orders)
    (
        "/api/v1/quotations",
        "get",
        ["q", "status", "customer_id", "opportunity_id", "sort", "limit", "offset"],
        None,
        "QuotationPage",
    ),
    ("/api/v1/quotations", "post", None, "QuotationInput", "Quotation"),
    ("/api/v1/quotations/{id}", "get", None, None, "Quotation"),
    ("/api/v1/quotations/{id}", "put", None, "QuotationInput", "Quotation"),
    ("/api/v1/quotations/{id}/send", "post", ["override_shipping"], None, "Quotation"),
    ("/api/v1/quotations/{id}/accept", "post", None, None, "Quotation"),
    ("/api/v1/quotations/{id}/convert", "post", None, "ConvertInput", "Order"),
    (
        "/api/v1/orders",
        "get",
        ["q", "customer_id", "status", "limit", "offset"],
        None,
        "OrderPage",
    ),
    ("/api/v1/orders/{id}", "get", None, None, "Order"),
    ("/api/v1/orders/{id}/send", "post", None, None, "Order"),
    ("/api/v1/orders/{id}/confirm", "post", None, "ConfirmOrderInput", "Order"),
    # Public KB & Customer Portal
    ("/api/v1/public/kb/{company_id}/categories", "get", ["language"], None, "[ReaderCategory]"),
    (
        "/api/v1/public/kb/{company_id}/entries",
        "get",
        ["q", "category_id", "tag", "language", "limit", "offset"],
        None,
        "[ReaderSummary]",
    ),
    ("/api/v1/public/kb/{company_id}/entries/{id}", "get", ["language"], None, "ReaderEntry"),
    ("/api/v1/portal/login-links", "post", None, "LoginLinkInput", ""),
    ("/api/v1/portal/sessions", "post", None, "SessionInput", "PortalSession"),
    ("/api/v1/portal/me", "get", None, None, "PortalProfile"),
    ("/api/v1/portal/tickets", "get", None, None, "[PortalTicket]"),
    ("/api/v1/portal/tickets/{id}", "get", None, None, "PortalTicketDetail"),
    ("/api/v1/portal/tickets", "post", None, "NewTicket", "PortalTicketDetail"),
    ("/api/v1/portal/tickets/{id}/messages", "post", None, "MessageInput", "PortalTicketDetail"),
    ("/api/v1/portal/orders", "get", None, None, "[PortalOrder]"),
    ("/api/v1/portal/orders/{id}", "get", None, None, "PortalOrderDetail"),
    ("/api/v1/portal/orders/{id}/confirm", "post", None, "ConfirmPortalOrder", "PortalOrderDetail"),
    # Helpdesk
    (
        "/api/v1/tickets",
        "get",
        [
            "q", "status", "owner", "customer_id", "category", "team_id",
            "mine", "unassigned", "sla", "tag", "unread", "watching",
            "escalated", "bundled", "limit", "offset",
        ],
        None,
        "TicketPage",
    ),
    ("/api/v1/tickets", "post", None, "NewTicketInput", "TicketDetail"),
    ("/api/v1/tickets/{id}", "get", None, None, "TicketDetail"),
    ("/api/v1/tickets/{id}", "put", None, "TicketInput", "TicketDetail"),
    ("/api/v1/tickets/{id}/replies", "post", None, "ReplyInput", "TicketDetail"),
    ("/api/v1/tickets/{id}/notes", "post", None, "NoteInput", "TicketDetail"),
    ("/api/v1/tickets/{id}/tags", "post", None, "TagInput", "TicketDetail"),
    ("/api/v1/tickets/{id}/time-entries", "get", None, None, "TimeEntries"),
    ("/api/v1/tickets/{id}/time-entries", "post", None, "TimeEntryInput", "TimeEntries"),
    ("/api/v1/tickets/{id}/escalate", "post", None, "EscalateInput", "TicketDetail"),
    ("/api/v1/tickets/{id}/status", "post", None, "TicketStatusInput", "TicketDetail"),
    ("/api/v1/prepared-answers", "get", ["q", "active", "kind", "team_id"], None, "[PreparedAnswer]"),
    # Administration
    ("/api/v1/admin/users", "get", None, None, "[AdminUser]"),
    ("/api/v1/admin/users", "post", None, "AdminUserCreate", "AdminUser"),
    ("/api/v1/admin/users/{id}", "put", None, "AdminUserUpdate", "AdminUser"),
    ("/api/v1/admin/service-accounts", "get", None, None, "[ServiceAccount]"),
    ("/api/v1/admin/service-accounts", "post", None, "ServiceAccountInput", "ServiceAccount"),
    ("/api/v1/admin/service-accounts/{id}", "put", None, "ServiceAccountInput", "ServiceAccount"),
    ("/api/v1/admin/service-accounts/{id}/keys", "post", None, "AccessKeyInput", "AccessKeyCreated"),
    ("/api/v1/admin/service-accounts/{id}/keys/{key_id}", "delete", None, None, ""),
    ("/api/v1/admin/users/{id}/invite", "post", None, None, ""),
    ("/api/v1/admin/users/{id}/oidc-subject", "put", None, "OidcSubjectInput", ""),
    ("/api/v1/roles", "get", None, None, "[RoleInfo]"),
    ("/api/v1/admin/modules", "get", None, None, "[ModuleInfo]"),
    ("/api/v1/admin/modules", "put", None, "ModulesInput", "[ModuleInfo]"),
    # Setup & Purchasing summary
    ("/api/v1/admin/worker", "get", None, None, "WorkerStatus"),
    ("/api/v1/suppliers", "get", ["active_only", "q", "limit"], None, "[Supplier]"),
    ("/api/v1/suppliers", "post", None, "NewSupplierInput", "Supplier"),
    (
        "/api/v1/suppliers/vat-check",
        "get",
        ["vat_number", "country_code", "exclude_id", "lookup"],
        None,
        "VatCheck",
    ),
    ("/api/v1/suppliers/{id}", "get", None, None, "Supplier"),
    ("/api/v1/suppliers/{id}", "put", None, "UpdateSupplierInput", "Supplier"),
    ("/api/v1/suppliers/{id}/products", "get", None, None, "[SupplierProduct]"),
    (
        "/api/v1/suppliers/{id}/products/{product_id}",
        "post",
        None,
        "SetSupplierProductInput",
        "SupplierProduct",
    ),
    ("/api/v1/suppliers/{id}/products/{product_id}", "delete", None, None, ""),
    ("/api/v1/products/{id}/suppliers", "get", None, None, "[SupplierProduct]"),
    ("/api/v1/purchase-orders", "get", ["supplier_id", "status"], None, "[PurchaseOrderSummary]"),
    ("/api/v1/purchase-orders", "post", None, "NewPurchaseOrderInput", "PurchaseOrderDetail"),
    ("/api/v1/purchase-orders/{id}", "get", None, None, "PurchaseOrderDetail"),
    (
        "/api/v1/purchase-orders/{id}",
        "put",
        None,
        "UpdatePurchaseOrderInput",
        "PurchaseOrderDetail",
    ),
    ("/api/v1/purchase-orders/{id}/approve", "post", None, None, "PurchaseOrderDetail"),
    ("/api/v1/purchase-orders/{id}/send", "post", None, None, "PurchaseOrderDetail"),
    ("/api/v1/purchase-orders/{id}/cancel", "post", None, None, "PurchaseOrderDetail"),
    ("/api/v1/purchase-orders/{id}/receipts", "get", None, None, "[GoodsReceiptSummary]"),
    (
        "/api/v1/purchase-orders/{id}/receipts",
        "post",
        None,
        "ReceiveGoodsInput",
        "GoodsReceiptDetail",
    ),
    ("/api/v1/goods-receipts/{id}", "get", None, None, "GoodsReceiptDetail"),
    # Inventory
    ("/api/v1/inventory/warehouses", "get", None, None, "[Warehouse]"),
    ("/api/v1/inventory/warehouses", "post", None, "WarehouseInput", "Warehouse"),
    ("/api/v1/inventory/warehouses/{id}", "put", None, "WarehouseInput", "Warehouse"),
    ("/api/v1/inventory/locations", "post", None, "LocationInput", "Location"),
    ("/api/v1/inventory/locations/{id}", "put", None, "LocationInput", "Location"),
    ("/api/v1/inventory/put-away", "get", ["warehouse_id"], None, "PutAwayList"),
    ("/api/v1/inventory/put-away", "post", None, "PutAwayInput", "StockMove"),
    ("/api/v1/inventory/put-away/rules", "get", ["warehouse_id"], None, "[PutAwayRule]"),
    ("/api/v1/inventory/put-away/rules", "post", None, "PutAwayRuleInput", "PutAwayRule"),
    ("/api/v1/inventory/put-away/rules/{id}", "put", None, "PutAwayRuleInput", "PutAwayRule"),
    ("/api/v1/inventory/put-away/rules/{id}", "delete", None, None, ""),
    ("/api/v1/inventory/warehouse-transfers", "get", ["status", "warehouse_id", "q", "limit", "offset"], None, "WarehouseTransferPage"),
    ("/api/v1/inventory/warehouse-transfers", "post", None, "NewWarehouseTransfer", "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}", "get", None, None, "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}", "put", None, "WarehouseTransferChange", "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}/cancel", "post", None, None, "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}/send", "post", None, "WarehouseTransferSend", "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}/receive", "post", None, "TransferArrivals", "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}/return", "post", None, "TransferArrivals", "WarehouseTransferDetail"),
    ("/api/v1/inventory/warehouse-transfers/{id}/write-off", "post", None, "TransferLosses", "WarehouseTransferDetail"),
    ("/api/v1/inventory/replenishment", "get", ["warehouse_id"], None, "ReplenishmentList"),
    ("/api/v1/inventory/replenishment", "post", None, "ReplenishmentInput", "StockMove"),
    ("/api/v1/inventory/replenishment/levels", "get", ["warehouse_id"], None, "[ReplenishmentLevel]"),
    ("/api/v1/inventory/replenishment/levels", "post", None, "ReplenishmentLevelInput", "ReplenishmentLevel"),
    ("/api/v1/inventory/replenishment/levels/{id}", "put", None, "ReplenishmentLevelInput", "ReplenishmentLevel"),
    ("/api/v1/inventory/replenishment/levels/{id}", "delete", None, None, ""),
    ("/api/v1/inventory/uoms", "get", None, None, "[Uom]"),
    ("/api/v1/inventory/uoms", "post", None, "UomInput", "Uom"),
    ("/api/v1/inventory/products/{id}/uoms", "get", None, None, "[ProductUom]"),
    ("/api/v1/inventory/products/{id}/uoms", "put", None, "ProductUomsInput", "[ProductUom]"),
    (
        "/api/v1/inventory/stock",
        "get",
        ["product_id", "warehouse_id", "location_id", "lot_id", "q", "include_zero", "limit", "offset"],
        None,
        "StockRowPage",
    ),
    (
        "/api/v1/inventory/stock/products",
        "get",
        ["product_id", "warehouse_id", "q", "in_stock", "below_reorder", "limit", "offset"],
        None,
        "ProductStockPage",
    ),
    ("/api/v1/inventory/lots", "get", ["product_id", "in_stock"], None, "[Lot]"),
    ("/api/v1/inventory/lots/{id}", "put", None, "LotInput", "Lot"),
    ("/api/v1/inventory/lots/{id}", "get", None, None, "LotDetail"),
    (
        "/api/v1/inventory/lots/page",
        "get",
        ["product_id", "in_stock", "status", "q", "limit", "offset"],
        None,
        "LotPage",
    ),
    ("/api/v1/inventory/lots/{id}/status", "put", None, "LotStatusInput", "LotDetail"),
    ("/api/v1/inventory/lots/{id}/trace", "get", None, None, "StockTrace"),
    ("/api/v1/inventory/serial-units/{id}/trace", "get", None, None, "StockTrace"),
    ("/api/v1/inventory/serial-counts", "get", ["status", "q", "limit", "offset"], None, "SerialCountPage"),
    ("/api/v1/inventory/serial-counts", "post", None, "SerialCountInput", "SerialCountDetail"),
    ("/api/v1/inventory/serial-counts/{id}", "get", None, None, "SerialCountDetail"),
    ("/api/v1/inventory/serial-counts/{id}/units", "post", None, "SerialScan", "SerialCountUnit"),
    ("/api/v1/inventory/serial-counts/{id}/units/{unit_id}", "delete", None, None, "SerialCountDetail"),
    ("/api/v1/inventory/serial-counts/{id}/post", "post", None, "SerialCountPosting", "SerialCountDetail"),
    ("/api/v1/inventory/serial-counts/{id}/cancel", "post", None, None, "SerialCountDetail"),
    ("/api/v1/inventory/recalls", "get", ["status", "q", "limit", "offset"], None, "RecallPage"),
    ("/api/v1/inventory/recalls", "post", None, "RecallInput", "RecallDetail"),
    ("/api/v1/inventory/recalls/{id}", "get", None, None, "RecallDetail"),
    ("/api/v1/inventory/recalls/{id}/refresh", "post", None, None, "RecallDetail"),
    ("/api/v1/inventory/recalls/{id}/customers", "post", None, "RecallCustomerInput", "RecallDetail"),
    ("/api/v1/inventory/recalls/{id}/customers/{customer_id}", "put", None, "RecallCustomerUpdate", "RecallDetail"),
    ("/api/v1/inventory/recalls/{id}/status", "put", None, "RecallStatusInput", "RecallDetail"),
    ("/api/v1/customers/mail-merge", "get", ["recall_id"], None, "MailMergePreview"),
    ("/api/v1/customers/mail-merge", "put", ["recall_id"], "MailMergeDraft", "MailMergePreview"),
    ("/api/v1/customers/mail-merge/history", "get", ["recall_id"], None, "[MailingDelivery]"),
    ("/api/v1/customers/mail-merge/{approval_id}/confirm", "post", ["recall_id"], None, ""),
    ("/api/v1/inventory/quarantine-rules", "get", None, None, "[QuarantineRule]"),
    ("/api/v1/inventory/quarantine-rules", "post", None, "QuarantineRuleInput", "QuarantineRule"),
    ("/api/v1/inventory/quarantine-rules/{id}", "delete", None, None, ""),
    (
        "/api/v1/inventory/moves",
        "get",
        ["product_id", "location_id", "lot_id", "serial_unit_id", "kind", "reference_type", "reference_id", "limit", "offset"],
        None,
        "MovePage",
    ),
    ("/api/v1/inventory/moves/{id}", "get", None, None, "StockMove"),
    ("/api/v1/inventory/receipts", "post", None, "ReceiptInput", "StockMove"),
    ("/api/v1/inventory/issues", "post", None, "IssueInput", "StockMove"),
    ("/api/v1/inventory/transfers", "post", None, "TransferInput", "StockMove"),
    ("/api/v1/inventory/adjustments", "post", None, "AdjustmentInput", "StockMove"),
    ("/api/v1/inventory/moves/{id}/reverse", "post", None, "ReverseInput", "StockMove"),
    (
        "/api/v1/inventory/count-accuracy",
        "get",
        ["warehouse_id", "from", "to"],
        None,
        "CountAccuracy",
    ),
    ("/api/v1/inventory/count-plans/{warehouse_id}", "get", None, None, "CountPlan"),
    ("/api/v1/inventory/count-plans/{warehouse_id}", "put", None, "CountPlanInput", "CountPlan"),
    ("/api/v1/inventory/count-plans/{warehouse_id}/counts", "post", None, None, "CountDetail"),
    (
        "/api/v1/inventory/count-plans/{warehouse_id}/products",
        "get",
        ["class", "unknown_cost", "q", "limit", "offset"],
        None,
        "CountClassPage",
    ),
    ("/api/v1/inventory/count-plans/{warehouse_id}/products/{product_id}", "put", None, "CountClassInput", ""),
    (
        "/api/v1/inventory/counts",
        "get",
        ["status", "warehouse_id", "q", "limit", "offset"],
        None,
        "CountPage",
    ),
    ("/api/v1/inventory/counts", "post", None, "CountInput", "CountDetail"),
    ("/api/v1/inventory/counts/{id}", "get", None, None, "CountDetail"),
    ("/api/v1/inventory/counts/{id}/lines", "put", None, "CountEntries", "CountDetail"),
    ("/api/v1/inventory/counts/{id}/post", "post", None, None, "CountDetail"),
    ("/api/v1/inventory/counts/{id}/cancel", "post", None, None, "CountDetail"),
    (
        "/api/v1/inventory/reservations",
        "get",
        ["product_id", "order_id", "limit", "offset"],
        None,
        "[ReservationRow]",
    ),
    ("/api/v1/inventory/order-lines/{id}/reservation", "get", None, None, "LineReservation"),
    (
        "/api/v1/inventory/order-lines/{id}/reservation",
        "put",
        None,
        "ReserveInput",
        "LineReservation",
    ),
    ("/api/v1/inventory/orders/{id}/availability", "get", None, None, "OrderAvailability"),
    ("/api/v1/inventory/integrity", "get", None, None, "Integrity"),
    ("/api/v1/inventory/balances/rebuild", "post", None, None, "Rebuilt"),
    ("/api/v1/admin/company/logo", "put", None, None, "CompanyLogoInfo"),
    ("/api/v1/admin/company/logo", "delete", None, None, ""),
    ("/api/v1/admin/company/settings", "put", None, "CompanySettingsInput", "Company"),
    ("/api/v1/admin/company/languages", "put", None, "CompanyLanguagesInput", "Company"),
    ("/api/v1/languages", "get", None, None, "[LanguageInfo]"),
    ("/api/v1/translations/{domain}", "get", None, None, "[CatalogueInfo]"),
    ("/api/v1/translations/{domain}/{language}", "get", None, None, "CatalogueDetail"),
    ("/api/v1/admin/translations/{domain}/{language}", "put", None, "CatalogueInput", "CatalogueDetail"),
    ("/api/v1/admin/translations/{domain}/{language}", "delete", None, None, ""),
    ("/api/v1/vat-rates", "get", None, None, "[CountryVatRate]"),
    ("/api/v1/admin/vat-rates", "post", None, "CountryVatRateInput", "CountryVatRate"),
    ("/api/v1/admin/vat-rates/{id}", "put", None, "CountryVatRateInput", "CountryVatRate"),
    ("/api/v1/admin/vat-rates/{id}", "delete", None, None, ""),
    ("/api/v1/price-zones", "get", None, None, "[PriceZone]"),
    ("/api/v1/price-zones", "post", None, "PriceZoneInput", "PriceZone"),
    ("/api/v1/price-zones/{id}", "put", None, "PriceZoneInput", "PriceZone"),
    ("/api/v1/price-zones/{id}", "delete", None, None, ""),
    ("/api/v1/admin/identity-providers", "get", None, None, "[IdentityProviderInfo]"),
    ("/api/v1/admin/identity-providers", "post", None, "IdentityProviderInput", "IdentityProviderInfo"),
    ("/api/v1/admin/identity-providers/{id}", "put", None, "IdentityProviderInput", "IdentityProviderInfo"),
    ("/api/v1/admin/identity-providers/{id}", "delete", ["confirm_lockout"], None, ""),
    ("/api/v1/admin/identity-providers/test", "post", None, "IdentityProviderTest", "IdentityProviderTestResult"),
    ("/api/v1/attribute-definitions", "get", ["scope"], None, "[AttributeDefinition]"),
    ("/api/v1/attribute-definitions", "post", None, "AttributeDefinitionInput", "AttributeDefinition"),
    ("/api/v1/attribute-definitions/{id}", "put", None, "AttributeDefinitionInput", "AttributeDefinition"),
    ("/api/v1/attribute-definitions/{id}", "delete", None, None, ""),
    ("/api/v1/custom-field-definitions", "get", ["entity"], None, "[CustomFieldDefinition]"),
    ("/api/v1/custom-field-definitions", "post", None, "CustomFieldDefinitionInput", "CustomFieldDefinition"),
    ("/api/v1/custom-field-definitions/{id}", "put", None, "CustomFieldDefinitionInput", "CustomFieldDefinition"),
    ("/api/v1/custom-field-definitions/{id}", "delete", None, None, ""),
    ("/api/v1/custom-fields/{entity}/{record_id}", "get", None, None, "CustomFieldValues"),
    ("/api/v1/custom-fields/{entity}/{record_id}", "put", None, "CustomFieldValuesInput", "CustomFieldValues"),
    ("/api/v1/baseline-item-types", "get", None, None, "[BaselineItemType]"),
    (
        "/api/v1/audit/events",
        "get",
        ["entity", "entity_id", "action", "user_id", "from", "to", "before_id", "limit"],
        None,
        "AuditPage",
    ),
    ("/api/v1/audit/facets", "get", None, None, "AuditFacets"),
    ("/api/v1/external-refs", "get", ["entity", "record_id"], None, "[ExternalRef]"),
    ("/api/v1/external-refs/sources", "get", ["entity"], None, "[ExternalSource]"),
    ("/api/v1/external-refs/{id}", "delete", None, None, ""),
    ("/api/v1/imports/entities", "get", None, None, "[ImportDescription]"),
    ("/api/v1/imports/files", "post", ["filename"], None, "ImportFile"),
    ("/api/v1/imports/files/{id}/preview", "get", ["sheet"], None, "ImportPreview"),
    ("/api/v1/imports/jobs", "get", ["status", "limit", "offset"], None, "ImportJobPage"),
    ("/api/v1/imports/jobs", "post", None, "CreateJob", "ImportJob"),
    ("/api/v1/imports/jobs/{id}", "get", None, None, "ImportJob"),
    ("/api/v1/imports/jobs/{id}/cancel", "post", None, None, "ImportJob"),
    ("/api/v1/imports/jobs/{id}/errors", "get", None, None, None),
    ("/api/v1/imports/mappings", "get", ["entity"], None, "[ImportMapping]"),
    ("/api/v1/imports/mappings", "put", None, "MappingInput", "ImportMapping"),
    ("/api/v1/imports/mappings/{id}", "delete", None, None, ""),
    ("/api/v1/document-templates", "get", None, None, "[DocumentTemplateInfo]"),
    ("/api/v1/document-templates/{name}", "get", None, None, "DocumentTemplate"),
    ("/api/v1/document-templates/{name}", "put", None, "DocumentTemplateInput", "DocumentTemplate"),
    ("/api/v1/document-templates/{name}", "delete", None, None, ""),
    ("/api/v1/document-templates/{name}/preview", "post", ["language"], "DocumentTemplateInput", None),
    ("/api/v1/packs", "get", None, None, "[LoadedPack]"),
    ("/api/v1/packs/export", "get", ["code", "name", "version"], None, "Pack"),
    ("/api/v1/packs/load", "post", ["dry_run"], "Pack", "PackReport"),
    ("/api/v1/imports/profiles/export", "post", None, "ProfileExportRequest", "ImportProfile"),
    ("/api/v1/imports/profiles/import", "post", None, "ProfileImportRequest", "ProfileImportReport"),
    # To-do
    (
        "/api/v1/todo/items",
        "get",
        ["scope", "done", "link_kind", "link_id", "due_before"],
        None,
        "[TodoItem]",
    ),
    # Calendar
    ("/api/v1/calendar/agenda", "get", ["from", "to", "users", "teams"], None, "Agenda"),
    ("/api/v1/calendar/directory", "get", None, None, "CalendarDirectory"),
    ("/api/v1/calendar/free-busy", "get", ["from", "to", "users", "teams", "resources", "exclude_event"], None, "FreeBusy"),
    ("/api/v1/calendar/suggestions", "get", ["from", "to", "duration_minutes", "users", "teams", "resources", "exclude_event", "limit", "any_time"], None, "Suggestions"),
    ("/api/v1/calendar/resources", "get", ["include_inactive"], None, "[CalendarResource]"),
    ("/api/v1/calendar/resources", "post", None, "ResourceInput", "CalendarResource"),
    ("/api/v1/calendar/resources/{id}", "patch", None, "ResourcePatch", "CalendarResource"),
    ("/api/v1/calendar/events", "post", None, "EventInput", "CalendarEvent"),
    ("/api/v1/calendar/events/{id}", "get", ["occurrence"], None, "CalendarEvent"),
    ("/api/v1/calendar/events/{id}", "patch", ["scope", "occurrence"], "EventPatch", "CalendarEvent"),
    ("/api/v1/calendar/events/{id}", "delete", ["scope", "occurrence"], None, ""),
    ("/api/v1/calendar/events/{id}/respond", "post", None, "RespondInput", "CalendarEvent"),
    ("/api/v1/calendar/settings", "get", None, None, "CalendarSettings"),
    ("/api/v1/calendar/settings", "put", None, "CalendarSettingsInput", "CalendarSettings"),
    ("/api/v1/calendar/company-time-zone", "put", None, "CompanyTimeZoneInput", "CalendarSettings"),
    ("/api/v1/calendar/feed-token", "get", None, None, "FeedTokenStatus"),
    ("/api/v1/calendar/feed-token", "post", None, None, "FeedTokenCreated"),
    ("/api/v1/calendar/feed-token", "delete", None, None, ""),
    ("/api/v1/calendar/microsoft-connection", "get", None, None, "MicrosoftConnectionView"),
    ("/api/v1/calendar/microsoft-connection", "put", None, "MicrosoftConnectionInput", "MicrosoftConnectionView"),
    ("/api/v1/calendar/microsoft-connection", "delete", None, None, ""),
    ("/api/v1/calendar/google-connection", "get", None, None, "GoogleConnectionView"),
    ("/api/v1/calendar/google-connection", "put", None, "GoogleConnectionInput", "GoogleConnectionView"),
    ("/api/v1/calendar/google-connection", "delete", None, None, ""),
    ("/api/v1/todo/items", "post", None, "TodoCreate", "TodoItem"),
    ("/api/v1/todo/items/counts", "get", None, None, "TodoCounts"),
    ("/api/v1/todo/items/{id}", "patch", None, "TodoPatch", "TodoItem"),
    ("/api/v1/todo/items/{id}", "delete", None, None, ""),
    ("/api/v1/todo/items/{id}/complete", "post", None, None, "TodoItem"),
    ("/api/v1/todo/items/{id}/reopen", "post", None, None, "TodoItem"),
    # Chatter
    ("/api/v1/chatter/{kind}/{id}/thread", "get", ["before_id", "limit"], None, "ThreadPage"),
    ("/api/v1/chatter/{kind}/{id}/notes", "post", None, "ChatterNoteInput", "ThreadItem"),
    ("/api/v1/chatter/notes/{id}", "patch", None, "ChatterNoteEdit", "ThreadItem"),
    ("/api/v1/chatter/notes/{id}", "delete", None, None, ""),
    ("/api/v1/chatter/{kind}/{id}/files", "post", ["filename", "client_id"], None, "FileInfo"),
    ("/api/v1/chatter/{kind}/{id}/files/{file_id}", "get", None, None, None),
    ("/api/v1/chatter/{kind}/{id}/activities", "get", None, None, "[Activity]"),
    ("/api/v1/chatter/{kind}/{id}/activities", "post", None, "ActivityInput", "Activity"),
    ("/api/v1/chatter/activities/{id}", "patch", None, "ActivityPatch", "Activity"),
    ("/api/v1/chatter/activities/{id}/done", "post", None, "ActivityDoneInput", ""),
    ("/api/v1/chatter/activities/{id}", "delete", None, None, ""),
    ("/api/v1/chatter/{kind}/{id}/followers", "get", None, None, "Followers"),
    ("/api/v1/chatter/{kind}/{id}/follow", "put", None, None, "Followers"),
    ("/api/v1/chatter/{kind}/{id}/follow", "delete", None, None, "Followers"),
    ("/api/v1/chatter/{kind}/{id}/followers", "post", None, "FollowerInput", "Followers"),
    ("/api/v1/chatter/{kind}/{id}/followers/{user_id}", "delete", None, None, "Followers"),
    ("/api/v1/chatter/{kind}/{id}/read", "post", None, None, ""),
    ("/api/v1/chatter/inbox", "get", None, None, "Inbox"),
    # Delivery & Shipping Requests
    (
        "/api/v1/deliveries",
        "get",
        ["status", "q", "customer_id", "planned_from", "planned_to", "limit", "offset"],
        None,
        "DeliveryPage",
    ),
    ("/api/v1/deliveries/{id}", "get", None, None, "DeliveryNote"),
    ("/api/v1/deliveries/{id}", "put", None, "UpdateDeliveryInput", "DeliveryNote"),
    ("/api/v1/deliveries/{id}/ship", "post", None, "ShipDeliveryInput", "DeliveryNote"),
    ("/api/v1/deliveries/{id}/cancel", "post", None, "CancelDeliveryInput", "DeliveryNote"),
    (
        "/api/v1/deliveries/{id}/lines/{line_id}/serial-units",
        "get",
        ["q"],
        None,
        "[SerialChoice]",
    ),
    ("/api/v1/deliveries/{id}/pdf", "get", ["lang"], None, None),
    (
        "/api/v1/delivery/order-lines/{id}/shipment-conversion",
        "put",
        None,
        "ShipmentConversionInput",
        "ShipmentConversion",
    ),
    ("/api/v1/delivery/settings", "get", None, None, "DeliverySettings"),
    ("/api/v1/delivery/settings", "put", None, "DeliverySettings", "DeliverySettings"),
    ("/api/v1/orders/{id}/deliveries", "get", None, None, "[DeliverySummary]"),
    ("/api/v1/orders/{id}/deliveries", "post", None, "CreateDeliveryInput", "DeliveryNote"),
    # Picking, packing and scanning
    ("/api/v1/inventory/scan", "get", ["code"], None, "ScanResult"),
    (
        "/api/v1/pick-lists",
        "get",
        ["status", "warehouse_id", "mine", "q", "limit", "offset"],
        None,
        "PickListPage",
    ),
    ("/api/v1/pick-lists", "post", None, "CreatePickListsInput", "[PickListSummary]"),
    (
        "/api/v1/pick-lists/candidates",
        "get",
        ["warehouse_id", "zone", "carrier", "planned_from", "planned_to"],
        None,
        "[PickCandidate]",
    ),
    ("/api/v1/pick-lists/{id}", "get", None, None, "PickList"),
    ("/api/v1/pick-lists/{id}/assignee", "put", None, "AssignPickListInput", "PickList"),
    ("/api/v1/pick-lists/{id}/close", "post", None, None, "PickList"),
    ("/api/v1/pick-lists/{id}/lines/{line_id}/confirm", "post", None, "ConfirmPickInput", "PickList"),
    ("/api/v1/deliveries/{id}/packing", "get", None, None, "Packing"),
    ("/api/v1/deliveries/{id}/packages", "post", None, "DeliveryPackageInput", "Packing"),
    ("/api/v1/deliveries/{id}/packages/{package_id}", "put", None, "DeliveryPackageInput", "Packing"),
    ("/api/v1/deliveries/{id}/packages/{package_id}", "delete", None, None, "Packing"),
    (
        "/api/v1/deliveries/{id}/packages/{package_id}/lines/{line_id}",
        "put",
        None,
        "PackQuantityInput",
        "Packing",
    ),
    ("/api/v1/deliveries/{id}/packing-slips", "get", ["package_id", "lang"], None, None),
    ("/api/v1/deliveries/{id}/package-labels", "get", ["package_id", "lang", "size"], None, None),
    ("/api/v1/shipping-requests", "get", ["status"], None, "[ShippingRequest]"),
    (
        "/api/v1/shipping-requests/{id}/request",
        "post",
        None,
        "MarkShippingRequestedInput",
        "ShippingRequest",
    ),
    (
        "/api/v1/shipping-requests/{id}/quote",
        "post",
        None,
        "ShippingQuoteInput",
        "ShippingRequest",
    ),
    # Price Lists
    ("/api/v1/price-lists", "get", None, None, "[PriceList]"),
    ("/api/v1/price-lists", "post", None, "PriceListInput", "PriceList"),
    ("/api/v1/price-lists/{id}", "get", None, None, "PriceList"),
    ("/api/v1/price-lists/{id}", "put", None, "PriceListInput", "PriceList"),
    ("/api/v1/price-lists/{id}", "delete", None, None, ""),
    ("/api/v1/price-lists/{id}/zones", "put", None, "[PriceListZoneInput]", "PriceList"),
    ("/api/v1/price-lists/{id}/groups", "get", None, None, "[PriceListGroup]"),
    ("/api/v1/price-lists/{id}/groups", "post", None, "PriceListGroupInput", "PriceListGroup"),
    (
        "/api/v1/price-lists/{id}/groups/{group_id}",
        "put",
        None,
        "PriceListGroupInput",
        "PriceListGroup",
    ),
    ("/api/v1/price-lists/{id}/groups/{group_id}", "delete", None, None, ""),
    ("/api/v1/price-lists/{id}/items", "get", None, None, "[PriceListItem]"),
    ("/api/v1/price-lists/{id}/items", "post", None, "PriceListItemInput", "PriceListItem"),
    (
        "/api/v1/price-lists/{id}/items/{item_id}",
        "put",
        None,
        "PriceListItemUpdate",
        "PriceListItem",
    ),
    ("/api/v1/price-lists/{id}/items/{item_id}", "delete", None, None, ""),
    ("/api/v1/price-lists/{id}/exports", "get", None, None, "[PriceListExport]"),
    ("/api/v1/price-lists/{id}/exports", "post", None, "PriceListExportInput", "PriceListExport"),
    (
        "/api/v1/price-lists/{id}/exports/{export_id}",
        "put",
        None,
        "PriceListExportInput",
        "PriceListExport",
    ),
    ("/api/v1/price-lists/{id}/exports/{export_id}", "delete", None, None, ""),
    (
        "/api/v1/price-lists/{id}/exports/per-chapter",
        "post",
        ["level"],
        None,
        "[PriceListExport]",
    ),
    ("/api/v1/price-lists/{id}/export-plan", "get", ["format"], None, "[ExportPlanEntry]"),
    (
        "/api/v1/price-lists/{id}/render",
        "post",
        ["zone_id", "lang", "export_id", "format"],
        None,
        None,
    ),
    # Finance (12 endpoints)
    ("/api/v1/finance/settings", "get", None, None, "FinanceSettings"),
    (
        "/api/v1/finance/settings",
        "put",
        None,
        "UpdateFinanceSettingsInput",
        "FinanceSettings",
    ),
    (
        "/api/v1/supplier-invoices",
        "get",
        ["status", "supplier_id", "purchase_order_id", "q", "limit", "offset"],
        None,
        "InvoicePage",
    ),
    (
        "/api/v1/supplier-invoices",
        "post",
        None,
        "NewInvoiceInput",
        "InvoiceDetail",
    ),
    (
        "/api/v1/supplier-invoices/{id}",
        "get",
        None,
        None,
        "InvoiceDetail",
    ),
    (
        "/api/v1/supplier-invoices/{id}",
        "put",
        None,
        "UpdateInvoiceInput",
        "InvoiceDetail",
    ),
    ("/api/v1/supplier-invoices/{id}", "delete", None, None, ""),
    (
        "/api/v1/supplier-invoices/{id}/approve",
        "post",
        None,
        "ApproveInvoiceInput",
        "InvoiceDetail",
    ),
    (
        "/api/v1/supplier-invoices/{id}/dispute",
        "post",
        None,
        "DisputeInvoiceInput",
        "InvoiceDetail",
    ),
    (
        "/api/v1/supplier-invoices/{id}/reopen",
        "post",
        None,
        None,
        "InvoiceDetail",
    ),
    (
        "/api/v1/supplier-invoices/{id}/submit-match",
        "post",
        None,
        None,
        "InvoiceDetail",
    ),
    # Customer Billing & Rebates (19 endpoints)
    (
        "/api/v1/customer-invoices",
        "get",
        ["kind", "status", "customer_id", "limit", "offset"],
        None,
        "[BillingSummary]",
    ),
    (
        "/api/v1/customer-invoices",
        "post",
        None,
        "InvoiceDraftInput",
        "BillingDocument",
    ),
    (
        "/api/v1/customer-invoices/credits",
        "post",
        None,
        "CreditDraftInput",
        "BillingDocument",
    ),
    (
        "/api/v1/customer-invoices/legacy",
        "post",
        None,
        "LegacyInvoiceInput",
        "BillingDocument",
    ),
    (
        "/api/v1/customer-invoices/{id}",
        "get",
        None,
        None,
        "BillingDocument",
    ),
    ("/api/v1/customer-invoices/{id}", "delete", None, None, ""),
    ("/api/v1/customer-invoices/{id}/pdf", "get", None, None, None),
    (
        "/api/v1/customer-invoices/{id}/post",
        "post",
        None,
        None,
        "BillingDocument",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/assignment",
        "get",
        None,
        None,
        "RebateAssignment",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/assignment",
        "put",
        None,
        "RebateAssignmentInput",
        "RebateAssignment",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/history",
        "get",
        None,
        None,
        "[RebateHistoricalTotal]",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/history",
        "put",
        None,
        "RebateHistoricalInput",
        "RebateHistoricalTotal",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/rates",
        "post",
        None,
        "RebateRateApprovalInput",
        "RebateRateReview",
    ),
    (
        "/api/v1/customer-rebates/customers/{customer}/rates/{year}",
        "get",
        None,
        None,
        "RebateRateReview",
    ),
    (
        "/api/v1/customer-rebates/schedules",
        "get",
        None,
        None,
        "[RebateSchedule]",
    ),
    (
        "/api/v1/customer-rebates/schedules",
        "post",
        None,
        "RebateScheduleInput",
        "RebateSchedule",
    ),
    (
        "/api/v1/customer-rebates/schedules/{schedule}",
        "put",
        None,
        "RebateScheduleInput",
        "RebateSchedule",
    ),
    (
        "/api/v1/customer-rebates/settings",
        "get",
        None,
        None,
        "RebateSettings",
    ),
    (
        "/api/v1/customer-rebates/settings",
        "put",
        None,
        "RebateSettings",
        "RebateSettings",
    ),
    # Repairs, Departments, Packages & Intake (32 endpoints)
    ("/api/v1/departments", "get", None, None, "[Department]"),
    ("/api/v1/departments", "post", None, "DepartmentInput", "Department"),
    ("/api/v1/departments/{id}", "put", None, "DepartmentInput", "Department"),
    (
        "/api/v1/repairs",
        "get",
        ["q", "status", "department", "assigned", "customer_id", "limit", "offset"],
        None,
        "RepairPage",
    ),
    ("/api/v1/repairs", "post", None, "NewRepairInput", "RepairDetail"),
    ("/api/v1/repairs/{id}", "get", None, None, "RepairDetail"),
    ("/api/v1/repairs/{id}", "put", None, "RepairInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/findings", "put", None, "FindingsInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/notes", "post", None, "RepairNoteInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/route", "post", None, "RouteInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/serial-unit", "put", None, "SerialUnitInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/status", "post", None, "StatusInput", "RepairDetail"),
    ("/api/v1/repairs/{id}/warranty", "get", None, None, "RepairWarranty"),
    (
        "/api/v1/repairs/{id}/warranty/override",
        "put",
        None,
        "WarrantyOverrideInput",
        "RepairDetail",
    ),
    (
        "/api/v1/repairs/{id}/warranty/override",
        "delete",
        None,
        "WarrantyOverrideInput",
        "RepairDetail",
    ),
    ("/api/v1/repairs/{id}/warranty/recheck", "post", None, None, "RepairWarranty"),
    ("/api/v1/repairs/{id}/packages", "get", None, None, "[Package]"),
    ("/api/v1/repairs/{id}/package-suggestions", "get", None, None, "[Package]"),
    (
        "/api/v1/repairs/{id}/photos",
        "post",
        ["caption", "filename", "client_id"],
        None,
        "RepairDetail",
    ),
    ("/api/v1/repairs/{id}/photos/{photo_id}", "get", None, None, None),
    ("/api/v1/tickets/{id}/repairs", "get", None, None, "[Repair]"),
    (
        "/api/v1/packages",
        "get",
        ["q", "status", "kind", "customer_id", "limit", "offset"],
        None,
        "PackagePage",
    ),
    ("/api/v1/packages", "post", None, "PackageInput", "PackageDetail"),
    ("/api/v1/packages/{id}", "get", None, None, "PackageDetail"),
    ("/api/v1/packages/{id}", "put", None, "PackageInput", "PackageDetail"),
    ("/api/v1/packages/{id}/open", "post", None, "PackageOpenInput", "PackageDetail"),
    ("/api/v1/packages/{id}/close", "post", None, "PackageCloseInput", "PackageDetail"),
    (
        "/api/v1/packages/{id}/photos",
        "post",
        ["caption", "filename", "client_id"],
        None,
        "PackageDetail",
    ),
    ("/api/v1/packages/{id}/photos/{photo_id}", "get", None, None, None),
    (
        "/api/v1/packages/{id}/repair-suggestions",
        "get",
        ["serial", "ticket", "product"],
        None,
        "PackageRepairSuggestions",
    ),
    (
        "/api/v1/packages/{id}/repairs",
        "post",
        None,
        "PackageRepairLinkInput",
        "RepairDetail",
    ),
    (
        "/api/v1/packages/{id}/repairs/{repair_id}",
        "delete",
        None,
        None,
        "PackageDetail",
    ),
    # Field Service (33 endpoints)
    (
        "/api/v1/field/jobs",
        "get",
        ["q", "status", "technician", "customer_id", "contract_id", "from", "to"],
        None,
        "[Job]",
    ),
    ("/api/v1/field/jobs", "post", None, "JobInput", "JobDetail"),
    ("/api/v1/field/my-jobs", "get", None, None, "[Job]"),
    ("/api/v1/field/jobs/{id}", "get", None, None, "JobDetail"),
    ("/api/v1/field/jobs/{id}", "put", None, "JobInput", "JobDetail"),
    ("/api/v1/field/jobs/{id}/start", "post", None, None, "JobDetail"),
    ("/api/v1/field/jobs/{id}/complete", "post", None, "CompleteInput", "JobDetail"),
    ("/api/v1/field/jobs/{id}/cancel", "post", None, "ReasonInput", "JobDetail"),
    ("/api/v1/field/jobs/{id}/reopen", "post", None, None, "JobDetail"),
    ("/api/v1/field/jobs/{id}/tasks", "post", None, "TaskInput", "JobDetail"),
    (
        "/api/v1/field/jobs/{id}/tasks/{task_id}/done",
        "post",
        None,
        "DoneInput",
        "JobDetail",
    ),
    ("/api/v1/field/jobs/{id}/work-logs", "post", None, "WorkLogInput", "JobDetail"),
    ("/api/v1/field/jobs/{id}/parts", "post", None, "PartInput", "JobDetail"),
    ("/api/v1/field/jobs/{id}/parts/{part_id}", "delete", None, None, "JobDetail"),
    ("/api/v1/field/jobs/{id}/equipment", "post", None, "EquipmentInput", "JobDetail"),
    (
        "/api/v1/field/jobs/{id}/equipment/{serial_unit_id}",
        "delete",
        None,
        None,
        "JobDetail",
    ),
    (
        "/api/v1/field/jobs/{id}/photos",
        "post",
        ["caption", "filename", "client_id"],
        None,
        "JobDetail",
    ),
    ("/api/v1/field/jobs/{id}/photos/{photo_id}", "get", None, None, None),
    (
        "/api/v1/field/jobs/{id}/signature",
        "post",
        ["signer_name", "client_id"],
        None,
        "JobDetail",
    ),
    ("/api/v1/field/jobs/{id}/signature", "get", None, None, None),
    (
        "/api/v1/field/jobs/{id}/signature/declined",
        "post",
        None,
        "DeclinedInput",
        "JobDetail",
    ),
    ("/api/v1/field/jobs/{id}/report", "get", ["language"], None, None),
    ("/api/v1/field/jobs/{id}/report/send", "post", None, None, "JobDetail"),
    ("/api/v1/field/customers/{id}/equipment", "get", None, None, "[CustomerEquipment]"),
    (
        "/api/v1/field/contracts",
        "get",
        ["q", "status", "customer_id"],
        None,
        "[ContractSummary]",
    ),
    ("/api/v1/field/contracts", "post", None, "ContractInput", "ContractDetail"),
    ("/api/v1/field/contracts/{id}", "get", None, None, "ContractDetail"),
    ("/api/v1/field/contracts/{id}", "put", None, "ContractInput", "ContractDetail"),
    ("/api/v1/field/contracts/{id}/activate", "post", None, None, "ContractDetail"),
    ("/api/v1/field/contracts/{id}/suspend", "post", None, None, "ContractDetail"),
    ("/api/v1/field/contracts/{id}/end", "post", None, None, "ContractDetail"),
    ("/api/v1/field/contracts/{id}/jobs", "get", None, None, "[Job]"),
    ("/api/v1/field/contracts/{id}/upcoming", "get", ["until"], None, "[UpcomingVisit]"),
    # Planning (19 endpoints)
    ("/api/v1/planning/board", "get", ["from", "to"], None, "Board"),
    (
        "/api/v1/planning/jobs/{id}/schedule",
        "put",
        ["dry_run", "force"],
        "ScheduleInput",
        "ScheduleResult",
    ),
    ("/api/v1/planning/jobs/{id}/skills", "get", None, None, "[Skill]"),
    ("/api/v1/planning/jobs/{id}/skills", "put", None, "JobSkillsInput", "[Skill]"),
    (
        "/api/v1/planning/suggestions/{job_id}",
        "get",
        ["from", "to"],
        None,
        "[SuggestionOut]",
    ),
    ("/api/v1/planning/settings", "get", None, None, "Settings"),
    ("/api/v1/planning/settings", "put", None, "Settings", "Settings"),
    ("/api/v1/planning/skills", "get", None, None, "[Skill]"),
    ("/api/v1/planning/skills", "post", None, "SkillInput", "Skill"),
    ("/api/v1/planning/skills/{id}", "put", None, "SkillInput", "Skill"),
    ("/api/v1/planning/skills/{id}", "delete", None, None, None),
    ("/api/v1/planning/users/{id}/skills", "get", None, None, "[UserSkill]"),
    (
        "/api/v1/planning/users/{id}/skills",
        "put",
        None,
        "UserSkillsInput",
        "[UserSkill]",
    ),
    (
        "/api/v1/planning/working-hours",
        "get",
        ["user_id", "defaults"],
        None,
        "[TechnicianHours]",
    ),
    (
        "/api/v1/planning/working-hours",
        "put",
        None,
        "WorkingHoursInput",
        "[TechnicianHours]",
    ),
    (
        "/api/v1/planning/absences",
        "get",
        ["user_id", "from", "to"],
        None,
        "[Absence]",
    ),
    ("/api/v1/planning/absences", "post", None, "AbsenceInput", "Absence"),
    ("/api/v1/planning/absences/{id}", "put", None, "AbsenceInput", "Absence"),
    ("/api/v1/planning/absences/{id}", "delete", None, None, None),
]

for path, method, query_params, req_schema, resp_schema in endpoints:
    check_path(path, method, query_params, req_schema, resp_schema)

checks = [
    # Demand forecasts
    ("crates/api-client/src/mrp.rs", "MrpForecast", "MrpForecast"),
    ("crates/api-client/src/mrp.rs", "MrpForecastPeriod", "MrpForecastPeriod"),
    ("crates/api-client/src/mrp.rs", "MrpForecastInput", "MrpForecastInput"),
    ("crates/api-client/src/mrp.rs", "MrpForecastUpdate", "MrpForecastUpdate"),
    # Error & Auth
    ("crates/api-client/src/error.rs", "ErrorBody", "ErrorBody"),
    ("crates/api-client/src/auth.rs", "PublicProvider", "PublicProvider"),
    ("crates/api-client/src/auth.rs", "EnvironmentInfo", "EnvironmentInfo"),
    ("crates/api-client/src/auth.rs", "Company", "Company"),
    ("crates/api-client/src/auth.rs", "Membership", "Membership"),
    ("crates/api-client/src/auth.rs", "MeModule", "MeModule"),
    ("crates/api-client/src/auth.rs", "Me", "Me"),
    ("crates/api-client/src/auth.rs", "ShortcutBinding", "ShortcutBinding"),
    ("crates/api-client/src/auth.rs", "UserPreferences", "UserPreferences"),
    # Products
    ("crates/api-client/src/products.rs", "Product", "Product"),
    ("crates/api-client/src/products.rs", "ProductPage", "ProductPage"),
    ("crates/api-client/src/products.rs", "ProductInput", "ProductInput"),
    # Customers
    ("crates/api-client/src/customers.rs", "Customer", "Customer"),
    ("crates/api-client/src/customers.rs", "CustomerPage", "CustomerPage"),
    ("crates/api-client/src/customers.rs", "CustomerInput", "CustomerInput"),
    # Sales
    ("crates/api-client/src/sales.rs", "QuotationSummary", "QuotationSummary"),
    ("crates/api-client/src/sales.rs", "QuotationPage", "QuotationPage"),
    ("crates/api-client/src/sales.rs", "VatGroup", "VatGroup"),
    ("crates/api-client/src/sales.rs", "SalesWarning", "SalesWarning"),
    ("crates/api-client/src/sales.rs", "SalesSuggestion", "SalesSuggestion"),
    ("crates/api-client/src/sales.rs", "QuotationLine", "QuotationLine"),
    ("crates/api-client/src/sales.rs", "Quotation", "Quotation"),
    ("crates/api-client/src/sales.rs", "QuotationLineInput", "QuotationLineInput"),
    ("crates/api-client/src/sales.rs", "QuotationInput", "QuotationInput"),
    ("crates/api-client/src/sales.rs", "ConvertInput", "ConvertInput"),
    ("crates/api-client/src/sales.rs", "OrderSummary", "OrderSummary"),
    ("crates/api-client/src/sales.rs", "OrderPage", "OrderPage"),
    ("crates/api-client/src/sales.rs", "OrderRevisionInfo", "OrderRevisionInfo"),
    ("crates/api-client/src/sales.rs", "OrderLine", "OrderLine"),
    ("crates/api-client/src/sales.rs", "Order", "Order"),
    ("crates/api-client/src/sales.rs", "OrderLineEdit", "OrderLineEdit"),
    ("crates/api-client/src/sales.rs", "OrderEditInput", "OrderEditInput"),
    ("crates/api-client/src/sales.rs", "ConfirmOrderInput", "ConfirmOrderInput"),
    # Public KB & Customer Portal
    ("crates/api-client/src/portal.rs", "ReaderCategory", "ReaderCategory"),
    ("crates/api-client/src/portal.rs", "ReaderSummary", "ReaderSummary"),
    ("crates/api-client/src/portal.rs", "ReaderImage", "ReaderImage"),
    ("crates/api-client/src/portal.rs", "ReaderLink", "ReaderLink"),
    ("crates/api-client/src/portal.rs", "ReaderEntry", "ReaderEntry"),
    ("crates/api-client/src/portal.rs", "LoginLinkInput", "LoginLinkInput"),
    ("crates/api-client/src/portal.rs", "SessionInput", "SessionInput"),
    ("crates/api-client/src/portal.rs", "PortalProfile", "PortalProfile"),
    ("crates/api-client/src/portal.rs", "PortalSession", "PortalSession"),
    ("crates/api-client/src/portal.rs", "PortalTicket", "PortalTicket"),
    ("crates/api-client/src/portal.rs", "FileInfo", "FileInfo"),
    ("crates/api-client/src/portal.rs", "PortalMessage", "PortalMessage"),
    ("crates/api-client/src/portal.rs", "PortalTicketDetail", "PortalTicketDetail"),
    ("crates/api-client/src/portal.rs", "NewTicket", "NewTicket"),
    ("crates/api-client/src/portal.rs", "MessageInput", "MessageInput"),
    ("crates/api-client/src/portal.rs", "PortalOrder", "PortalOrder"),
    ("crates/api-client/src/portal.rs", "PortalOrderLine", "PortalOrderLine"),
    ("crates/api-client/src/portal.rs", "PortalOrderDetail", "PortalOrderDetail"),
    ("crates/api-client/src/portal.rs", "ConfirmPortalOrder", "ConfirmPortalOrder"),
    # Helpdesk
    ("crates/api-client/src/helpdesk.rs", "TargetState", "TargetState"),
    ("crates/api-client/src/helpdesk.rs", "TicketSla", "TicketSla"),
    ("crates/api-client/src/helpdesk.rs", "TicketSummary", "Ticket"),
    ("crates/api-client/src/helpdesk.rs", "TicketPage", "TicketPage"),
    ("crates/api-client/src/helpdesk.rs", "TicketArticle", "Article"),
    ("crates/api-client/src/helpdesk.rs", "TicketWatcher", "Watcher"),
    ("crates/api-client/src/helpdesk.rs", "TicketReader", "Reader"),
    ("crates/api-client/src/helpdesk.rs", "TicketDetail", "TicketDetail"),
    ("crates/api-client/src/helpdesk.rs", "CreateTicketInput", "NewTicketInput"),
    ("crates/api-client/src/helpdesk.rs", "UpdateTicketInput", "TicketInput"),
    ("crates/api-client/src/helpdesk.rs", "LibraryPdf", "LibraryPdf"),
    ("crates/api-client/src/helpdesk.rs", "ReplyInput", "ReplyInput"),
    ("crates/api-client/src/helpdesk.rs", "NoteInput", "NoteInput"),
    ("crates/api-client/src/helpdesk.rs", "TagInput", "TagInput"),
    ("crates/api-client/src/helpdesk.rs", "TicketTimeEntry", "TimeEntry"),
    ("crates/api-client/src/helpdesk.rs", "TicketTimeEntries", "TimeEntries"),
    ("crates/api-client/src/helpdesk.rs", "TimeEntryInput", "TimeEntryInput"),
    ("crates/api-client/src/helpdesk.rs", "EscalateInput", "EscalateInput"),
    ("crates/api-client/src/helpdesk.rs", "TicketStatusInput", "TicketStatusInput"),
    ("crates/api-client/src/helpdesk.rs", "AnswerText", "AnswerText"),
    ("crates/api-client/src/helpdesk.rs", "PreparedAnswer", "PreparedAnswer"),
    # Administration
    ("crates/api-client/src/admin.rs", "AdminUser", "AdminUser"),
    ("crates/api-client/src/admin.rs", "AdminUserCreate", "AdminUserCreate"),
    ("crates/api-client/src/admin.rs", "AdminUserUpdate", "AdminUserUpdate"),
    ("crates/api-client/src/admin.rs", "ServiceAccount", "ServiceAccount"),
    ("crates/api-client/src/admin.rs", "ServiceAccountInput", "ServiceAccountInput"),
    ("crates/api-client/src/admin.rs", "AccessKeyInfo", "AccessKeyInfo"),
    ("crates/api-client/src/admin.rs", "AccessKeyInput", "AccessKeyInput"),
    ("crates/api-client/src/admin.rs", "AccessKeyCreated", "AccessKeyCreated"),
    ("crates/api-client/src/admin.rs", "RoleInfo", "RoleInfo"),
    ("crates/api-client/src/admin.rs", "ModuleInfo", "ModuleInfo"),
    ("crates/api-client/src/admin.rs", "ModulesInput", "ModulesInput"),
    ("crates/api-client/src/admin.rs", "OidcSubjectInput", "OidcSubjectInput"),
    ("crates/api-client/src/admin.rs", "CompanyLogoInfo", "CompanyLogoInfo"),
    ("crates/api-client/src/admin.rs", "CompanySettingsInput", "CompanySettingsInput"),
    ("crates/api-client/src/admin.rs", "CompanyLanguagesInput", "CompanyLanguagesInput"),
    ("crates/api-client/src/admin.rs", "LanguageInfo", "LanguageInfo"),
    ("crates/api-client/src/admin.rs", "Outage", "Outage"),
    ("crates/api-client/src/admin.rs", "WorkerStatus", "WorkerStatus"),
    # Setup & Purchasing summary
    ("crates/api-client/src/setup.rs", "SetupStatus", "SetupStatus"),
    ("crates/api-client/src/setup.rs", "ProvisionSpec", "ProvisionSpec"),
    ("crates/api-client/src/setup.rs", "BootstrapRequest", "BootstrapRequest"),
    ("crates/api-client/src/setup.rs", "AdminSummary", "AdminSummary"),
    ("crates/api-client/src/setup.rs", "BootstrapResult", "BootstrapResult"),
    ("crates/api-client/src/suppliers.rs", "Supplier", "Supplier"),
    ("crates/api-client/src/suppliers.rs", "SupplierInput", "NewSupplierInput"),
    ("crates/api-client/src/suppliers.rs", "UpdateSupplierInput", "UpdateSupplierInput"),
    ("crates/api-client/src/suppliers.rs", "SupplierProduct", "SupplierProduct"),
    ("crates/api-client/src/suppliers.rs", "SupplierProductInput", "SetSupplierProductInput"),
    ("crates/api-client/src/suppliers.rs", "VatDuplicate", "VatDuplicate"),
    ("crates/api-client/src/suppliers.rs", "ViesLookup", "ViesLookup"),
    ("crates/api-client/src/suppliers.rs", "VatCheck", "VatCheck"),
    ("crates/api-client/src/suppliers.rs", "PurchaseOrderSummary", "PurchaseOrderSummary"),
    ("crates/api-client/src/suppliers.rs", "NewPoLineInput", "NewPoLineInput"),
    ("crates/api-client/src/suppliers.rs", "NewPurchaseOrderInput", "NewPurchaseOrderInput"),
    ("crates/api-client/src/suppliers.rs", "UpdatePurchaseOrderInput", "UpdatePurchaseOrderInput"),
    ("crates/api-client/src/suppliers.rs", "PurchaseOrderLine", "PurchaseOrderLine"),
    ("crates/api-client/src/suppliers.rs", "PurchaseOrderDetail", "PurchaseOrderDetail"),
    ("crates/api-client/src/suppliers.rs", "GoodsReceiptSummary", "GoodsReceiptSummary"),
    ("crates/api-client/src/suppliers.rs", "GoodsReceiptLine", "GoodsReceiptLine"),
    ("crates/api-client/src/suppliers.rs", "GoodsReceiptDetail", "GoodsReceiptDetail"),
    ("crates/api-client/src/suppliers.rs", "ReceiveGoodsLineInput", "ReceiveGoodsLineInput"),
    ("crates/api-client/src/suppliers.rs", "ReceiveGoodsInput", "ReceiveGoodsInput"),
    # Inventory
    ("crates/api-client/src/inventory.rs", "Location", "Location"),
    ("crates/api-client/src/inventory.rs", "LocationInput", "LocationInput"),
    ("crates/api-client/src/inventory.rs", "PutAwayLine", "PutAwayLine"),
    ("crates/api-client/src/inventory.rs", "PutAwayUnit", "PutAwayUnit"),
    ("crates/api-client/src/inventory.rs", "PutAwayProposal", "PutAwayProposal"),
    ("crates/api-client/src/inventory.rs", "PutAwayList", "PutAwayList"),
    ("crates/api-client/src/inventory.rs", "PutAwayInput", "PutAwayInput"),
    ("crates/api-client/src/inventory.rs", "PutAwayRule", "PutAwayRule"),
    ("crates/api-client/src/inventory.rs", "PutAwayRuleInput", "PutAwayRuleInput"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentLine", "ReplenishmentLine"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentProposal", "ReplenishmentProposal"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentUnit", "ReplenishmentUnit"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentList", "ReplenishmentList"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentInput", "ReplenishmentInput"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentLevel", "ReplenishmentLevel"),
    ("crates/api-client/src/inventory.rs", "ReplenishmentLevelInput", "ReplenishmentLevelInput"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransfer", "WarehouseTransfer"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferLine", "WarehouseTransferLine"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferDetail", "WarehouseTransferDetail"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferPage", "WarehouseTransferPage"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferLineInput", "WarehouseTransferLineInput"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferInput", "WarehouseTransferInput"),
    ("crates/api-client/src/transfers.rs", "WarehouseTransferSend", "WarehouseTransferSend"),
    ("crates/api-client/src/transfers.rs", "TransferArrival", "TransferArrival"),
    ("crates/api-client/src/transfers.rs", "TransferArrivals", "TransferArrivals"),
    ("crates/api-client/src/transfers.rs", "TransferLoss", "TransferLoss"),
    ("crates/api-client/src/transfers.rs", "TransferLosses", "TransferLosses"),
    ("crates/api-client/src/inventory.rs", "Warehouse", "Warehouse"),
    ("crates/api-client/src/inventory.rs", "WarehouseInput", "WarehouseInput"),
    ("crates/api-client/src/inventory.rs", "Uom", "Uom"),
    ("crates/api-client/src/inventory.rs", "UomInput", "UomInput"),
    ("crates/api-client/src/inventory.rs", "ProductUom", "ProductUom"),
    ("crates/api-client/src/inventory.rs", "ProductUomsInput", "ProductUomsInput"),
    ("crates/api-client/src/inventory.rs", "Lot", "Lot"),
    ("crates/api-client/src/inventory.rs", "LotInput", "LotInput"),
    ("crates/api-client/src/inventory.rs", "LotPage", "LotPage"),
    ("crates/api-client/src/inventory.rs", "LotStatusChange", "LotStatusChange"),
    ("crates/api-client/src/inventory.rs", "LotDetail", "LotDetail"),
    ("crates/api-client/src/inventory.rs", "LotStatusInput", "LotStatusInput"),
    ("crates/api-client/src/inventory.rs", "StockTraceLink", "StockTraceLink"),
    ("crates/api-client/src/inventory.rs", "StockTraceEvent", "StockTraceEvent"),
    ("crates/api-client/src/inventory.rs", "StockTraceItem", "StockTraceItem"),
    ("crates/api-client/src/inventory.rs", "StockTraceCustomer", "StockTraceCustomer"),
    ("crates/api-client/src/inventory.rs", "StockTrace", "StockTrace"),
    ("crates/api-client/src/inventory.rs", "SerialCount", "SerialCount"),
    ("crates/api-client/src/inventory.rs", "SerialCountUnit", "SerialCountUnit"),
    ("crates/api-client/src/inventory.rs", "SerialCountDetail", "SerialCountDetail"),
    ("crates/api-client/src/inventory.rs", "SerialCountPage", "SerialCountPage"),
    ("crates/api-client/src/inventory.rs", "SerialCountInput", "SerialCountInput"),
    ("crates/api-client/src/inventory.rs", "SerialScan", "SerialScan"),
    ("crates/api-client/src/inventory.rs", "MissingUnit", "MissingUnit"),
    ("crates/api-client/src/inventory.rs", "SerialCountPosting", "SerialCountPosting"),
    ("crates/api-client/src/inventory.rs", "ReceivedGoods", "ReceivedGoods"),
    ("crates/api-client/src/inventory.rs", "Recall", "Recall"),
    ("crates/api-client/src/inventory.rs", "RecallPage", "RecallPage"),
    ("crates/api-client/src/inventory.rs", "RecallCustomer", "RecallCustomer"),
    ("crates/api-client/src/inventory.rs", "RecallDetail", "RecallDetail"),
    ("crates/api-client/src/inventory.rs", "RecallInput", "RecallInput"),
    ("crates/api-client/src/inventory.rs", "RecallCustomerInput", "RecallCustomerInput"),
    ("crates/api-client/src/inventory.rs", "RecallCustomerUpdate", "RecallCustomerUpdate"),
    ("crates/api-client/src/inventory.rs", "RecallStatusInput", "RecallStatusInput"),
    ("crates/api-client/src/inventory.rs", "QuarantineRule", "QuarantineRule"),
    ("crates/api-client/src/inventory.rs", "QuarantineRuleInput", "QuarantineRuleInput"),
    ("crates/api-client/src/inventory.rs", "StockRow", "StockRow"),
    ("crates/api-client/src/inventory.rs", "StockRowPage", "StockRowPage"),
    ("crates/api-client/src/inventory.rs", "ProductStock", "ProductStock"),
    ("crates/api-client/src/inventory.rs", "ProductStockPage", "ProductStockPage"),
    ("crates/api-client/src/inventory.rs", "StockMove", "StockMove"),
    ("crates/api-client/src/inventory.rs", "MovePage", "MovePage"),
    ("crates/api-client/src/inventory.rs", "ReceiptInput", "ReceiptInput"),
    ("crates/api-client/src/inventory.rs", "IssueInput", "IssueInput"),
    ("crates/api-client/src/inventory.rs", "TransferInput", "TransferInput"),
    ("crates/api-client/src/inventory.rs", "AdjustmentInput", "AdjustmentInput"),
    ("crates/api-client/src/inventory.rs", "ReverseInput", "ReverseInput"),
    ("crates/api-client/src/inventory.rs", "Count", "Count"),
    ("crates/api-client/src/inventory.rs", "CountPage", "CountPage"),
    ("crates/api-client/src/inventory.rs", "CountLine", "CountLine"),
    ("crates/api-client/src/inventory.rs", "CountDetail", "CountDetail"),
    ("crates/api-client/src/inventory.rs", "CountAccuracy", "CountAccuracy"),
    ("crates/api-client/src/inventory.rs", "AccuracyFigures", "AccuracyFigures"),
    ("crates/api-client/src/inventory.rs", "AccuracyGroup", "AccuracyGroup"),
    ("crates/api-client/src/inventory.rs", "AccuracyProduct", "AccuracyProduct"),
    ("crates/api-client/src/inventory.rs", "CountPlan", "CountPlan"),
    ("crates/api-client/src/inventory.rs", "CountPlanClass", "CountPlanClass"),
    ("crates/api-client/src/inventory.rs", "CountPlanInput", "CountPlanInput"),
    ("crates/api-client/src/inventory.rs", "CountClass", "CountClass"),
    ("crates/api-client/src/inventory.rs", "CountClassPage", "CountClassPage"),
    ("crates/api-client/src/inventory.rs", "CountClassInput", "CountClassInput"),
    ("crates/api-client/src/inventory.rs", "CountInput", "CountInput"),
    ("crates/api-client/src/inventory.rs", "CountEntry", "CountEntry"),
    ("crates/api-client/src/inventory.rs", "CountEntries", "CountEntries"),
    ("crates/api-client/src/inventory.rs", "Allocation", "Allocation"),
    ("crates/api-client/src/inventory.rs", "LineReservation", "LineReservation"),
    ("crates/api-client/src/inventory.rs", "ReserveInput", "ReserveInput"),
    ("crates/api-client/src/inventory.rs", "ReservationRow", "ReservationRow"),
    ("crates/api-client/src/inventory.rs", "LineAvailability", "LineAvailability"),
    ("crates/api-client/src/inventory.rs", "OrderAvailability", "OrderAvailability"),
    ("crates/api-client/src/inventory.rs", "BalanceDifference", "BalanceDifference"),
    ("crates/api-client/src/inventory.rs", "Integrity", "Integrity"),
    ("crates/api-client/src/inventory.rs", "Rebuilt", "Rebuilt"),
    ("crates/api-client/src/translations.rs", "CatalogueInfo", "CatalogueInfo"),
    ("crates/api-client/src/translations.rs", "CatalogueDetail", "CatalogueDetail"),
    ("crates/api-client/src/translations.rs", "CatalogueInput", "CatalogueInput"),
    ("crates/api-client/src/vat.rs", "CountryVatRate", "CountryVatRate"),
    ("crates/api-client/src/vat.rs", "CountryVatRateInput", "CountryVatRateInput"),
    ("crates/api-client/src/price_zones.rs", "PriceZone", "PriceZone"),
    ("crates/api-client/src/price_zones.rs", "PriceZoneInput", "PriceZoneInput"),
    ("crates/api-client/src/identity.rs", "IdentityProviderInfo", "IdentityProviderInfo"),
    ("crates/api-client/src/identity.rs", "IdentityProviderInput", "IdentityProviderInput"),
    ("crates/api-client/src/identity.rs", "IdentityProviderTest", "IdentityProviderTest"),
    ("crates/api-client/src/identity.rs", "BindingResult", "BindingResult"),
    ("crates/api-client/src/identity.rs", "TokenTestResult", "TokenTestResult"),
    ("crates/api-client/src/identity.rs", "IdentityProviderTestResult", "IdentityProviderTestResult"),
    ("crates/api-client/src/attributes.rs", "SelectOption", "SelectOption"),
    ("crates/api-client/src/attributes.rs", "AttributeDefinition", "AttributeDefinition"),
    ("crates/api-client/src/attributes.rs", "AttributeDefinitionInput", "AttributeDefinitionInput"),
    ("crates/api-client/src/attributes.rs", "BaselineItemType", "BaselineItemType"),
    ("crates/api-client/src/custom_fields.rs", "ChoiceOption", "ChoiceOption"),
    ("crates/api-client/src/custom_fields.rs", "CustomFieldDefinition", "CustomFieldDefinition"),
    ("crates/api-client/src/custom_fields.rs", "CustomFieldDefinitionInput", "CustomFieldDefinitionInput"),
    ("crates/api-client/src/custom_fields.rs", "CustomFieldValues", "CustomFieldValues"),
    ("crates/api-client/src/custom_fields.rs", "CustomFieldValuesInput", "CustomFieldValuesInput"),
    ("crates/api-client/src/audit.rs", "AuditEvent", "AuditEvent"),
    ("crates/api-client/src/audit.rs", "AuditPage", "AuditPage"),
    ("crates/api-client/src/audit.rs", "AuditFacets", "AuditFacets"),
    ("crates/api-client/src/imports.rs", "ExternalRef", "ExternalRef"),
    ("crates/api-client/src/imports.rs", "ExternalSource", "ExternalSource"),
    ("crates/api-client/src/imports.rs", "ImportColumn", "ImportColumn"),
    ("crates/api-client/src/imports.rs", "ImportDescription", "ImportDescription"),
    ("crates/api-client/src/imports.rs", "ImportFile", "ImportFile"),
    ("crates/api-client/src/imports.rs", "ImportPreview", "ImportPreview"),
    ("crates/api-client/src/imports.rs", "StoredError", "StoredError"),
    ("crates/api-client/src/imports.rs", "ImportJob", "ImportJob"),
    ("crates/api-client/src/imports.rs", "ImportJobPage", "ImportJobPage"),
    ("crates/api-client/src/imports.rs", "ColumnPair", "ColumnPair"),
    ("crates/api-client/src/imports.rs", "ImportMapping", "ImportMapping"),
    ("crates/api-client/src/imports.rs", "MappingInput", "MappingInput"),
    ("crates/api-client/src/imports.rs", "PackInfo", "PackInfo"),
    ("crates/api-client/src/imports.rs", "PackItem", "PackItem"),
    ("crates/api-client/src/imports.rs", "PackReport", "PackReport"),
    ("crates/api-client/src/imports.rs", "LoadedPack", "LoadedPack"),
    ("crates/api-client/src/imports.rs", "DocumentTemplateInfo", "DocumentTemplateInfo"),
    ("crates/api-client/src/imports.rs", "DocumentTemplate", "DocumentTemplate"),
    ("crates/api-client/src/imports.rs", "DocumentTemplateInput", "DocumentTemplateInput"),
    ("crates/api-client/src/imports.rs", "CreateJob", "CreateJob"),
    ("crates/api-client/src/imports.rs", "ProfileExportRequest", "ProfileExportRequest"),
    ("crates/api-client/src/imports.rs", "ProfileImportRequest", "ProfileImportRequest"),
    ("crates/api-client/src/imports.rs", "ProfileFieldReport", "ProfileFieldReport"),
    ("crates/api-client/src/imports.rs", "ProfileMappingReport", "ProfileMappingReport"),
    ("crates/api-client/src/imports.rs", "ProfileImportReport", "ProfileImportReport"),
    # Calendar
    ("crates/api-client/src/calendar.rs", "Attendee", "Attendee"),
    ("crates/api-client/src/calendar.rs", "CalendarEvent", "CalendarEvent"),
    ("crates/api-client/src/calendar.rs", "AttendeeInput", "AttendeeInput"),
    ("crates/api-client/src/calendar.rs", "EventInput", "EventInput"),
    ("crates/api-client/src/calendar.rs", "EventPatch", "EventPatch"),
    ("crates/api-client/src/calendar.rs", "RespondInput", "RespondInput"),
    ("crates/api-client/src/calendar.rs", "AgendaItem", "AgendaItem"),
    ("crates/api-client/src/calendar.rs", "AgendaUser", "AgendaUser"),
    ("crates/api-client/src/calendar.rs", "Agenda", "Agenda"),
    ("crates/api-client/src/calendar.rs", "BusyBlock", "BusyBlock"),
    ("crates/api-client/src/calendar.rs", "FreeBusyUser", "FreeBusyUser"),
    ("crates/api-client/src/calendar.rs", "FreeBusy", "FreeBusy"),
    ("crates/api-client/src/calendar.rs", "FreeBusyResource", "FreeBusyResource"),
    ("crates/api-client/src/calendar.rs", "CalendarResource", "CalendarResource"),
    ("crates/api-client/src/calendar.rs", "EventResource", "EventResource"),
    ("crates/api-client/src/calendar.rs", "ResourceInput", "ResourceInput"),
    ("crates/api-client/src/calendar.rs", "ResourcePatch", "ResourcePatch"),
    ("crates/api-client/src/calendar.rs", "Suggestions", "Suggestions"),
    ("crates/api-client/src/calendar.rs", "CalendarSettings", "CalendarSettings"),
    ("crates/api-client/src/calendar.rs", "CalendarSettingsInput", "CalendarSettingsInput"),
    ("crates/api-client/src/calendar.rs", "CompanyTimeZoneInput", "CompanyTimeZoneInput"),
    ("crates/api-client/src/calendar.rs", "FeedTokenStatus", "FeedTokenStatus"),
    ("crates/api-client/src/calendar.rs", "FeedTokenCreated", "FeedTokenCreated"),
    ("crates/api-client/src/calendar.rs", "MicrosoftConnection", "MicrosoftConnection"),
    ("crates/api-client/src/calendar.rs", "MicrosoftConnectionView", "MicrosoftConnectionView"),
    ("crates/api-client/src/calendar.rs", "MicrosoftConnectionInput", "MicrosoftConnectionInput"),
    ("crates/api-client/src/calendar.rs", "GoogleConnection", "GoogleConnection"),
    ("crates/api-client/src/calendar.rs", "GoogleConnectionView", "GoogleConnectionView"),
    ("crates/api-client/src/calendar.rs", "GoogleConnectionInput", "GoogleConnectionInput"),
    ("crates/api-client/src/calendar.rs", "DirectoryUser", "DirectoryUser"),
    ("crates/api-client/src/calendar.rs", "DirectoryTeam", "DirectoryTeam"),
    ("crates/api-client/src/calendar.rs", "CalendarDirectory", "CalendarDirectory"),
    # To-do
    ("crates/api-client/src/todo.rs", "TodoItem", "TodoItem"),
    ("crates/api-client/src/todo.rs", "TodoCreate", "TodoCreate"),
    ("crates/api-client/src/todo.rs", "TodoPatch", "TodoPatch"),
    ("crates/api-client/src/todo.rs", "TodoCounts", "TodoCounts"),
    # Chatter
    ("crates/api-client/src/chatter.rs", "ThreadItem", "ThreadItem"),
    ("crates/api-client/src/chatter.rs", "ThreadPage", "ThreadPage"),
    ("crates/api-client/src/chatter.rs", "ChatterNoteInput", "ChatterNoteInput"),
    ("crates/api-client/src/chatter.rs", "ChatterNoteEdit", "ChatterNoteEdit"),
    ("crates/api-client/src/chatter.rs", "Activity", "Activity"),
    ("crates/api-client/src/chatter.rs", "ActivityInput", "ActivityInput"),
    ("crates/api-client/src/chatter.rs", "ActivityPatch", "ActivityPatch"),
    ("crates/api-client/src/chatter.rs", "ActivityDoneInput", "ActivityDoneInput"),
    ("crates/api-client/src/chatter.rs", "Follower", "Follower"),
    ("crates/api-client/src/chatter.rs", "Followers", "Followers"),
    ("crates/api-client/src/chatter.rs", "FollowerInput", "FollowerInput"),
    ("crates/api-client/src/chatter.rs", "InboxRecord", "InboxRecord"),
    ("crates/api-client/src/chatter.rs", "InboxActivity", "InboxActivity"),
    ("crates/api-client/src/chatter.rs", "Inbox", "Inbox"),
    # Delivery & Shipping Requests
    ("crates/api-client/src/picking.rs", "PickListSummary", "PickListSummary"),
    ("crates/api-client/src/picking.rs", "PickListPage", "PickListPage"),
    ("crates/api-client/src/picking.rs", "PickListLine", "PickListLine"),
    ("crates/api-client/src/picking.rs", "PickCandidate", "PickCandidate"),
    ("crates/api-client/src/picking.rs", "CreatePickListsInput", "CreatePickListsInput"),
    ("crates/api-client/src/picking.rs", "AssignPickListInput", "AssignPickListInput"),
    ("crates/api-client/src/picking.rs", "ConfirmPickInput", "ConfirmPickInput"),
    ("crates/api-client/src/picking.rs", "PackingLine", "PackingLine"),
    ("crates/api-client/src/picking.rs", "DeliveryPackageContent", "DeliveryPackageContent"),
    ("crates/api-client/src/picking.rs", "DeliveryPackage", "DeliveryPackage"),
    ("crates/api-client/src/picking.rs", "Packing", "Packing"),
    ("crates/api-client/src/picking.rs", "DeliveryPackageInput", "DeliveryPackageInput"),
    ("crates/api-client/src/picking.rs", "PackQuantityInput", "PackQuantityInput"),
    ("crates/api-client/src/picking.rs", "ScanMatch", "ScanMatch"),
    ("crates/api-client/src/delivery.rs", "Closure", "Closure"),
    ("crates/api-client/src/delivery.rs", "ClosureWarning", "ClosureWarning"),
    ("crates/api-client/src/delivery.rs", "DeliveryShipTo", "DeliveryShipTo"),
    ("crates/api-client/src/delivery.rs", "DeliveryShipToInput", "DeliveryShipToInput"),
    ("crates/api-client/src/delivery.rs", "DeliverySummary", "DeliverySummary"),
    ("crates/api-client/src/delivery.rs", "DeliveryPage", "DeliveryPage"),
    ("crates/api-client/src/delivery.rs", "DeliveryNoteLine", "DeliveryNoteLine"),
    ("crates/api-client/src/delivery.rs", "DeliveryNote", "DeliveryNote"),
    ("crates/api-client/src/delivery.rs", "DeliveryLineInput", "DeliveryLineInput"),
    ("crates/api-client/src/delivery.rs", "CreateDeliveryInput", "CreateDeliveryInput"),
    ("crates/api-client/src/delivery.rs", "UpdateDeliveryInput", "UpdateDeliveryInput"),
    ("crates/api-client/src/delivery.rs", "ShipDeliveryInput", "ShipDeliveryInput"),
    ("crates/api-client/src/delivery.rs", "CancelDeliveryInput", "CancelDeliveryInput"),
    ("crates/api-client/src/delivery.rs", "SerialChoice", "SerialChoice"),
    ("crates/api-client/src/delivery.rs", "DeliverySettings", "DeliverySettings"),
    ("crates/api-client/src/delivery.rs", "ShipmentConversionInput", "ShipmentConversionInput"),
    ("crates/api-client/src/delivery.rs", "ShipmentConversion", "ShipmentConversion"),
    ("crates/api-client/src/sales.rs", "ShippingRequest", "ShippingRequest"),
    ("crates/api-client/src/sales.rs", "MarkShippingRequestedInput", "MarkShippingRequestedInput"),
    ("crates/api-client/src/sales.rs", "ShippingQuoteInput", "ShippingQuoteInput"),
    # Price Lists
    ("crates/api-client/src/price_lists.rs", "PriceListSettings", "PriceListSettings"),
    ("crates/api-client/src/price_lists.rs", "PriceListZone", "PriceListZone"),
    ("crates/api-client/src/price_lists.rs", "PriceListZoneInput", "PriceListZoneInput"),
    ("crates/api-client/src/price_lists.rs", "PriceList", "PriceList"),
    ("crates/api-client/src/price_lists.rs", "PriceListInput", "PriceListInput"),
    ("crates/api-client/src/price_lists.rs", "PriceListGroup", "PriceListGroup"),
    ("crates/api-client/src/price_lists.rs", "PriceListGroupInput", "PriceListGroupInput"),
    ("crates/api-client/src/price_lists.rs", "PriceListItem", "PriceListItem"),
    ("crates/api-client/src/price_lists.rs", "PriceListItemInput", "PriceListItemInput"),
    ("crates/api-client/src/price_lists.rs", "PriceListItemUpdate", "PriceListItemUpdate"),
    ("crates/api-client/src/price_lists.rs", "PriceListExport", "PriceListExport"),
    ("crates/api-client/src/price_lists.rs", "PriceListExportInput", "PriceListExportInput"),
    ("crates/api-client/src/price_lists.rs", "ExportPlanEntry", "ExportPlanEntry"),
    # Finance
    ("crates/api-client/src/finance.rs", "FinanceSettings", "FinanceSettings"),
    ("crates/api-client/src/finance.rs", "UpdateFinanceSettingsInput", "UpdateFinanceSettingsInput"),
    ("crates/api-client/src/finance.rs", "InvoiceSummary", "InvoiceSummary"),
    ("crates/api-client/src/finance.rs", "InvoicePage", "InvoicePage"),
    ("crates/api-client/src/finance.rs", "InvoiceLine", "InvoiceLine"),
    ("crates/api-client/src/finance.rs", "LineMatch", "LineMatch"),
    ("crates/api-client/src/finance.rs", "MatchReport", "MatchReport"),
    ("crates/api-client/src/finance.rs", "InvoiceDetail", "InvoiceDetail"),
    ("crates/api-client/src/finance.rs", "InvoiceLineInput", "InvoiceLineInput"),
    ("crates/api-client/src/finance.rs", "NewInvoiceInput", "NewInvoiceInput"),
    ("crates/api-client/src/finance.rs", "UpdateInvoiceInput", "UpdateInvoiceInput"),
    ("crates/api-client/src/finance.rs", "ApproveInvoiceInput", "ApproveInvoiceInput"),
    ("crates/api-client/src/finance.rs", "DisputeInvoiceInput", "DisputeInvoiceInput"),
    # Customer Billing & Rebates
    ("crates/api-client/src/customer_billing.rs", "BillingSummary", "BillingSummary"),
    ("crates/api-client/src/customer_billing.rs", "BillingParty", "BillingParty"),
    ("crates/api-client/src/customer_billing.rs", "BillingLine", "BillingLine"),
    ("crates/api-client/src/customer_billing.rs", "RebateProgress", "RebateProgress"),
    ("crates/api-client/src/customer_billing.rs", "BillingDocument", "BillingDocument"),
    ("crates/api-client/src/customer_billing.rs", "InvoiceDraftLineInput", "InvoiceDraftLineInput"),
    ("crates/api-client/src/customer_billing.rs", "InvoiceDraftInput", "InvoiceDraftInput"),
    ("crates/api-client/src/customer_billing.rs", "CreditDraftLineInput", "CreditDraftLineInput"),
    ("crates/api-client/src/customer_billing.rs", "CreditDraftInput", "CreditDraftInput"),
    ("crates/api-client/src/customer_billing.rs", "LegacyInvoiceLineInput", "LegacyInvoiceLineInput"),
    ("crates/api-client/src/customer_billing.rs", "LegacyInvoiceInput", "LegacyInvoiceInput"),
    ("crates/api-client/src/customer_billing.rs", "RebateTier", "RebateTier"),
    ("crates/api-client/src/customer_billing.rs", "RebateSchedule", "RebateSchedule"),
    ("crates/api-client/src/customer_billing.rs", "RebateScheduleInput", "RebateScheduleInput"),
    ("crates/api-client/src/customer_billing.rs", "RebateAssignment", "RebateAssignment"),
    ("crates/api-client/src/customer_billing.rs", "RebateAssignmentInput", "RebateAssignmentInput"),
    ("crates/api-client/src/customer_billing.rs", "RebateHistoricalTotal", "RebateHistoricalTotal"),
    ("crates/api-client/src/customer_billing.rs", "RebateHistoricalInput", "RebateHistoricalInput"),
    ("crates/api-client/src/customer_billing.rs", "RebateRateReview", "RebateRateReview"),
    ("crates/api-client/src/customer_billing.rs", "RebateRateApprovalInput", "RebateRateApprovalInput"),
    ("crates/api-client/src/customer_billing.rs", "RebateWording", "RebateWording"),
    ("crates/api-client/src/customer_billing.rs", "RebateSettings", "RebateSettings"),
    # Repairs, Departments, Packages & Intake
    ("crates/api-client/src/repairs.rs", "DepartmentMember", "Member"),
    ("crates/api-client/src/repairs.rs", "Department", "Department"),
    ("crates/api-client/src/repairs.rs", "DepartmentInput", "DepartmentInput"),
    ("crates/api-client/src/repairs.rs", "Repair", "Repair"),
    ("crates/api-client/src/repairs.rs", "RepairEvent", "RepairEvent"),
    ("crates/api-client/src/repairs.rs", "RepairPhoto", "Photo"),
    ("crates/api-client/src/repairs.rs", "RepairDetail", "RepairDetail"),
    ("crates/api-client/src/repairs.rs", "RepairPage", "RepairPage"),
    ("crates/api-client/src/repairs.rs", "NewRepairInput", "NewRepairInput"),
    ("crates/api-client/src/repairs.rs", "RepairInput", "RepairInput"),
    ("crates/api-client/src/repairs.rs", "RepairStatusInput", "StatusInput"),
    ("crates/api-client/src/repairs.rs", "RepairRouteInput", "RouteInput"),
    ("crates/api-client/src/repairs.rs", "RepairNoteInput", "RepairNoteInput"),
    ("crates/api-client/src/repairs.rs", "FindingsInput", "FindingsInput"),
    ("crates/api-client/src/repairs.rs", "SerialUnitInput", "SerialUnitInput"),
    ("crates/api-client/src/repairs.rs", "SerialUnitRef", "SerialUnitRef"),
    ("crates/api-client/src/repairs.rs", "RepairWarranty", "RepairWarranty"),
    ("crates/api-client/src/repairs.rs", "WarrantyOverrideInput", "WarrantyOverrideInput"),
    ("crates/api-client/src/repairs.rs", "Package", "Package"),
    ("crates/api-client/src/repairs.rs", "PackageEvent", "PackageEvent"),
    ("crates/api-client/src/repairs.rs", "PackageRepairRef", "PackageRepairRef"),
    ("crates/api-client/src/repairs.rs", "PackageDetail", "PackageDetail"),
    ("crates/api-client/src/repairs.rs", "PackagePage", "PackagePage"),
    ("crates/api-client/src/repairs.rs", "PackageInput", "PackageInput"),
    ("crates/api-client/src/repairs.rs", "PackageOpenInput", "PackageOpenInput"),
    ("crates/api-client/src/repairs.rs", "PackageCloseInput", "PackageCloseInput"),
    ("crates/api-client/src/repairs.rs", "RepairSuggestion", "RepairSuggestion"),
    ("crates/api-client/src/repairs.rs", "PackageRepairSuggestions", "PackageRepairSuggestions"),
    ("crates/api-client/src/repairs.rs", "PackageNewRepairInput", "PackageNewRepairInput"),
    ("crates/api-client/src/repairs.rs", "PackageRepairLinkInput", "PackageRepairLinkInput"),
    # Field Service
    ("crates/api-client/src/field.rs", "FieldTechnician", "Technician"),
    ("crates/api-client/src/field.rs", "SitePhone", "SitePhone"),
    ("crates/api-client/src/field.rs", "JobTask", "Task"),
    ("crates/api-client/src/field.rs", "WorkLog", "WorkLog"),
    ("crates/api-client/src/field.rs", "JobPhoto", "JobPhoto"),
    ("crates/api-client/src/field.rs", "JobEquipment", "JobEquipment"),
    ("crates/api-client/src/field.rs", "JobPart", "JobPart"),
    ("crates/api-client/src/field.rs", "JobSignature", "JobSignature"),
    ("crates/api-client/src/field.rs", "Job", "Job"),
    ("crates/api-client/src/field.rs", "JobDetail", "JobDetail"),
    ("crates/api-client/src/field.rs", "JobInput", "JobInput"),
    ("crates/api-client/src/field.rs", "TaskInput", "TaskInput"),
    ("crates/api-client/src/field.rs", "DoneInput", "DoneInput"),
    ("crates/api-client/src/field.rs", "CompleteInput", "CompleteInput"),
    ("crates/api-client/src/field.rs", "ReasonInput", "ReasonInput"),
    ("crates/api-client/src/field.rs", "WorkLogInput", "WorkLogInput"),
    ("crates/api-client/src/field.rs", "EquipmentInput", "EquipmentInput"),
    ("crates/api-client/src/field.rs", "PartInput", "PartInput"),
    ("crates/api-client/src/field.rs", "DeclinedInput", "DeclinedInput"),
    ("crates/api-client/src/field.rs", "EquipmentJob", "EquipmentJob"),
    ("crates/api-client/src/field.rs", "CustomerEquipment", "CustomerEquipment"),
    ("crates/api-client/src/field.rs", "ContractSummary", "ContractSummary"),
    ("crates/api-client/src/field.rs", "VisitTemplate", "VisitTemplate"),
    ("crates/api-client/src/field.rs", "ContractDetail", "ContractDetail"),
    ("crates/api-client/src/field.rs", "TemplateInput", "TemplateInput"),
    ("crates/api-client/src/field.rs", "ContractInput", "ContractInput"),
    ("crates/api-client/src/field.rs", "UpcomingVisit", "UpcomingVisit"),
    # Planning
    ("crates/api-client/src/planning.rs", "Conflict", "Conflict"),
    ("crates/api-client/src/planning.rs", "PlanningSettings", "Settings"),
    ("crates/api-client/src/planning.rs", "Skill", "Skill"),
    ("crates/api-client/src/planning.rs", "SkillInput", "SkillInput"),
    ("crates/api-client/src/planning.rs", "UserSkill", "UserSkill"),
    ("crates/api-client/src/planning.rs", "UserSkillInput", "UserSkillInput"),
    ("crates/api-client/src/planning.rs", "UserSkillsInput", "UserSkillsInput"),
    ("crates/api-client/src/planning.rs", "JobSkillsInput", "JobSkillsInput"),
    ("crates/api-client/src/planning.rs", "TechnicianHours", "TechnicianHours"),
    ("crates/api-client/src/planning.rs", "HoursSlotInput", "HoursSlotInput"),
    ("crates/api-client/src/planning.rs", "WorkingHoursInput", "WorkingHoursInput"),
    ("crates/api-client/src/planning.rs", "Absence", "Absence"),
    ("crates/api-client/src/planning.rs", "AbsenceInput", "AbsenceInput"),
    ("crates/api-client/src/planning.rs", "BoardJob", "BoardJob"),
    ("crates/api-client/src/planning.rs", "BoardTechnician", "BoardTechnician"),
    ("crates/api-client/src/planning.rs", "Board", "Board"),
    ("crates/api-client/src/planning.rs", "ScheduleInput", "ScheduleInput"),
    ("crates/api-client/src/planning.rs", "ScheduleResult", "ScheduleResult"),
    ("crates/api-client/src/planning.rs", "SuggestionOut", "SuggestionOut"),
]

rust_to_schema = {struct_name: schema_name for _, struct_name, schema_name in checks}
rust_to_schema["EnvKind"] = "EnvKind"
rust_to_schema["ImportShortPosition"] = "ImportShortPosition"
rust_to_schema["ImportTitleConflict"] = "ImportTitleConflict"
rust_to_schema["LineStatus"] = "LineStatus"
rust_to_schema["RenderFormat"] = "RenderFormat"
rust_to_schema["QuotationStatus"] = "QuotationStatus"
rust_to_schema["PercentBase"] = "PercentBase"
rust_to_schema["DefinitionKind"] = "DefinitionKind"
rust_to_schema["CustomFieldEntity"] = "CustomFieldEntity"
rust_to_schema["CustomFieldKind"] = "CustomFieldKind"
rust_to_schema["ColumnKind"] = "ColumnKind"
rust_to_schema["WorkerState"] = "WorkerState"
rust_to_schema["ActivityKind"] = "ActivityKind"
rust_to_schema["TodoScope"] = "TodoScope"
rust_to_schema["VatStatus"] = "VatStatus"
rust_to_schema["ViesState"] = "ViesState"
rust_to_schema["ConflictKind"] = "ConflictKind"
rust_to_schema["Severity"] = "Severity"
rust_to_schema["MeetingVisibility"] = "MeetingVisibility"
rust_to_schema["EventStatus"] = "EventStatus"
rust_to_schema["AttendeeRole"] = "AttendeeRole"
rust_to_schema["AttendeeResponse"] = "AttendeeResponse"
rust_to_schema["RecurrenceScope"] = "RecurrenceScope"
rust_to_schema["MeetingRecordKind"] = "MeetingRecordKind"
rust_to_schema["AgendaKind"] = "AgendaKind"

for rs_path, struct_name, schema_name in checks:
    check_schema_fields(rs_path, struct_name, schema_name, rust_to_schema)

symbols = [
    ("crates/api-client/src/products.rs", r"pub type CreateProductRequest = ProductInput;", "CreateProductRequest"),
    ("crates/api-client/src/products.rs", r"pub type UpdateProductRequest = ProductInput;", "UpdateProductRequest"),
    ("crates/api-client/src/products.rs", r"pub async fn get_product\(", "Client::get_product"),
    ("crates/api-client/src/products.rs", r"pub async fn create_product\(", "Client::create_product"),
    ("crates/api-client/src/products.rs", r"pub async fn update_product\(", "Client::update_product"),
    ("crates/api-client/src/customers.rs", r"pub type CreateCustomerRequest = CustomerInput;", "CreateCustomerRequest"),
    ("crates/api-client/src/customers.rs", r"pub type UpdateCustomerRequest = CustomerInput;", "UpdateCustomerRequest"),
    ("crates/api-client/src/customers.rs", r"pub async fn get_customer\(", "Client::get_customer"),
    ("crates/api-client/src/customers.rs", r"pub async fn create_customer\(", "Client::create_customer"),
    ("crates/api-client/src/customers.rs", r"pub async fn update_customer\(", "Client::update_customer"),
    ("crates/api-client/src/sales.rs", r"pub type CreateQuotationRequest = QuotationInput;", "CreateQuotationRequest"),
    ("crates/api-client/src/sales.rs", r"pub type UpdateQuotationRequest = QuotationInput;", "UpdateQuotationRequest"),
    ("crates/api-client/src/sales.rs", r"pub type ConvertQuotationRequest = ConvertInput;", "ConvertQuotationRequest"),
    ("crates/api-client/src/sales.rs", r"pub type ConfirmOrderRequest = ConfirmOrderInput;", "ConfirmOrderRequest"),
    ("crates/api-client/src/sales.rs", r"pub async fn list_quotations\(", "Client::list_quotations"),
    ("crates/api-client/src/sales.rs", r"pub async fn list_orders\(", "Client::list_orders"),
    ("crates/api-client/src/portal.rs", r"pub async fn request_portal_login_link\(", "Client::request_portal_login_link"),
    ("crates/api-client/src/portal.rs", r"pub async fn list_portal_tickets\(", "Client::list_portal_tickets"),
    ("crates/api-client/src/portal.rs", r"pub async fn list_portal_orders\(", "Client::list_portal_orders"),
    ("crates/api-client/src/helpdesk.rs", r"pub async fn list_tickets\(", "Client::list_tickets"),
    ("crates/api-client/src/helpdesk.rs", r"pub async fn list_prepared_answers\(", "Client::list_prepared_answers"),
]

for rs_path, pattern, label in symbols:
    check_symbol(rs_path, pattern, label)

print(f"OK: {len(checks)} DTO structs and {len(endpoints)} endpoints match api/openapi.json")
PY

// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_family.dart';
import 'import_column.dart';

part 'import_description.g.dart';

/// The serialisable description of an importable entity: what a later admin endpoint lists.
@JsonSerializable()
class ImportDescription {
  const ImportDescription({
    required this.auditEntity,
    required this.columns,
    required this.fileStem,
    required this.key,
    required this.keyColumn,
    required this.keyColumns,
    required this.requiredAny,
    this.customFields,
    this.externalRefs,
    this.families,
    this.keyOptionalWithExternalId,
  });
  
  factory ImportDescription.fromJson(Map<String, Object?> json) => _$ImportDescriptionFromJson(json);
  
  /// Name of the entity in audit events (`customer`, `product`).
  @JsonKey(name: 'audit_entity')
  final String auditEntity;
  final List<ImportColumn> columns;

  /// The record has custom fields (ADR 0118): the name of the entity there (`customer`,.
  /// `contact`, `supplier`, `product`). A mapping or a file may then use the field `cf_<key>`.
  /// for every ACTIVE custom field the company defined for it (`GET /custom-field-definitions`;.
  /// a retired definition is refused), and an export has one such column per active.
  /// definition. Null when the entity has none.
  @JsonKey(includeIfNull: false,name: 'custom_fields')
  final String? customFields;

  /// The entity keeps external references (ADR 0103): a mapping may use the reserved fields.
  /// `external_id` and `external_source`, and a run may match rows on `external_id`.
  @JsonKey(includeIfNull: false,name: 'external_refs')
  final bool? externalRefs;

  /// The keys of the entity's keyed column families, for the caller's company. Empty in the.
  /// static description ([`Importable::describe`]); filled by the listing of entities.
  @JsonKey(includeIfNull: false)
  final List<ColumnFamily>? families;

  /// File stem of an export and name of its sheet.
  @JsonKey(name: 'file_stem')
  final String fileStem;

  /// Stable key of the entity (`customers`, `products`).
  final String key;

  /// The first (for most entities the only) column of the key; upserts match on the key.
  @JsonKey(name: 'key_column')
  final String keyColumn;

  /// The columns that together identify a record, e.g. `product_code`, `zone`, `valid_from`.
  @JsonKey(name: 'key_columns')
  final List<String> keyColumns;

  /// A row without a key value is allowed when the run matches on `external_id` and the row.
  /// has an external id (ADR 0121): the row is then identified by its reference alone. A.
  /// mapping screen need not require the key column for such a run.
  @JsonKey(includeIfNull: false,name: 'key_optional_with_external_id')
  final bool? keyOptionalWithExternalId;

  /// Groups of fields of which a new record needs at least one (e.g. a VAT rate or a VAT.
  /// category): no single field of a group is required on its own.
  @JsonKey(name: 'required_any')
  final List<List<String>> requiredAny;

  Map<String, Object?> toJson() => _$ImportDescriptionToJson(this);
}

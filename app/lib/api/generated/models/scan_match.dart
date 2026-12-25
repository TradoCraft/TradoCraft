// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'scan_match.g.dart';

/// One thing a code stands for. `kind` says which fields are filled in.
@JsonSerializable()
class ScanMatch {
  const ScanMatch({
    required this.id,
    required this.kind,
    required this.label,
    this.deliveryNoteId,
    this.expiryDate,
    this.locationId,
    this.lotId,
    this.lotNumber,
    this.number,
    this.productCode,
    this.productId,
    this.productName,
    this.quantity,
    this.serialNumber,
    this.serialUnitId,
    this.status,
    this.tracking,
    this.unit,
    this.uomCode,
    this.warehouseId,
  });
  
  factory ScanMatch.fromJson(Map<String, Object?> json) => _$ScanMatchFromJson(json);
  
  /// The delivery note a package belongs to.
  @JsonKey(includeIfNull: false,name: 'delivery_note_id')
  final String? deliveryNoteId;
  @JsonKey(includeIfNull: false,name: 'expiry_date')
  final DateTime? expiryDate;

  /// The id of the record of this kind.
  final String id;

  /// product | location | lot | serial_unit | delivery_note | package | pick_list |.
  /// purchase_order | goods_receipt.
  final String kind;

  /// What to show: a code with a name, or a document number.
  final String label;

  /// The location: the scanned one, or where a serial unit is.
  @JsonKey(includeIfNull: false,name: 'location_id')
  final String? locationId;

  /// The lot, when it exists. A GS1 code can name a lot that is not known yet (then only.
  /// `lot_number` is set, and a receipt creates it).
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;

  /// The number of a delivery note, pick list, purchase order or goods receipt; of a package,.
  /// the number of its delivery note.
  @JsonKey(includeIfNull: false)
  final String? number;
  @JsonKey(includeIfNull: false,name: 'product_code')
  final String? productCode;
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  @JsonKey(includeIfNull: false,name: 'product_name')
  final String? productName;

  /// Stock units one scan stands for: the factor of the barcode's unit, times the count of a.
  /// GS1 code (AI 37). Set for products.
  @JsonKey(includeIfNull: false)
  final String? quantity;
  @JsonKey(includeIfNull: false,name: 'serial_number')
  final String? serialNumber;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// The status of a serial unit, delivery note, pick list or purchase order; of a package, of.
  /// its delivery note.
  @JsonKey(includeIfNull: false)
  final String? status;

  /// none | serial | lot
  @JsonKey(includeIfNull: false)
  final String? tracking;

  /// The stock unit of the product.
  @JsonKey(includeIfNull: false)
  final String? unit;

  /// The unit the barcode is for (a box), when it is not the stock unit.
  @JsonKey(includeIfNull: false,name: 'uom_code')
  final String? uomCode;
  @JsonKey(includeIfNull: false,name: 'warehouse_id')
  final String? warehouseId;

  Map<String, Object?> toJson() => _$ScanMatchToJson(this);
}

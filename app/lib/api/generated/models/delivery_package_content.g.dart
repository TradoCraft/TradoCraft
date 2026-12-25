// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'delivery_package_content.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DeliveryPackageContent _$DeliveryPackageContentFromJson(
  Map<String, dynamic> json,
) => DeliveryPackageContent(
  deliveryNoteLineId: json['delivery_note_line_id'] as String,
  quantity: json['quantity'] as String,
);

Map<String, dynamic> _$DeliveryPackageContentToJson(
  DeliveryPackageContent instance,
) => <String, dynamic>{
  'delivery_note_line_id': instance.deliveryNoteLineId,
  'quantity': instance.quantity,
};

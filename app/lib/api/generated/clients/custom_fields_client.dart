// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/custom_field_definition.dart';
import '../models/custom_field_definition_input.dart';
import '../models/custom_field_entity.dart';
import '../models/custom_field_values.dart';
import '../models/custom_field_values_input.dart';

part 'custom_fields_client.g.dart';

@RestApi()
abstract class CustomFieldsClient {
  factory CustomFieldsClient(Dio dio, {String? baseUrl}) = _CustomFieldsClient;

  /// The definitions of the company, retired ones included (a record keeps showing a retired.
  /// field's stored value). Needs the read permission of the entity: `customers.read` (customers,.
  /// contacts), `purchasing.read` (suppliers) or `products.read` (products); `custom_fields.admin`.
  /// is enough for every entity, so an administrator can list what they administer.
  ///
  /// [entity] - Only the definitions of this entity; without it, those of every entity the caller may.
  /// read.
  @GET('/api/v1/custom-field-definitions')
  Future<List<CustomFieldDefinition>> listDefinitions({
    @Query('entity') CustomFieldEntity? entity,
  });

  @POST('/api/v1/custom-field-definitions')
  Future<CustomFieldDefinition> createDefinition({
    @Body() required CustomFieldDefinitionInput body,
  });

  /// Replaces a definition. Its entity, key and kind cannot change once a record holds a value for.
  /// it (409), and an option that a record uses cannot be removed (409).
  @PUT('/api/v1/custom-field-definitions/{id}')
  Future<CustomFieldDefinition> updateDefinition({
    @Path('id') required String id,
    @Body() required CustomFieldDefinitionInput body,
  });

  /// Deletes an unused definition. One that a record holds a value for is refused with 409:.
  /// deactivate it with `active: false` instead, which keeps the values readable.
  @DELETE('/api/v1/custom-field-definitions/{id}')
  Future<void> deleteDefinition({
    @Path('id') required String id,
  });

  /// The custom values of a record. Needs the read permission of the entity.
  @GET('/api/v1/custom-fields/{entity}/{record_id}')
  Future<CustomFieldValues> getValues({
    @Path('entity') required CustomFieldEntity entity,
    @Path('record_id') required String recordId,
  });

  /// Sets and clears custom values of a record: the keys named are changed, the others keep their.
  /// value. A key needs an active definition (422 otherwise); a null or empty string clears it.
  /// Needs the write permission of the entity. 409 `record_changed` when `expected_version` is old.
  @PUT('/api/v1/custom-fields/{entity}/{record_id}')
  Future<CustomFieldValues> putValues({
    @Path('entity') required CustomFieldEntity entity,
    @Path('record_id') required String recordId,
    @Body() required CustomFieldValuesInput body,
  });
}

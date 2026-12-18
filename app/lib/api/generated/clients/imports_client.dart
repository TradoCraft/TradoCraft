// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'dart:io';

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/column_values.dart';
import '../models/create_job.dart';
import '../models/external_ref.dart';
import '../models/external_source.dart';
import '../models/format.dart';
import '../models/import_description.dart';
import '../models/import_file.dart';
import '../models/import_job.dart';
import '../models/import_job_page.dart';
import '../models/import_mapping.dart';
import '../models/import_preview.dart';
import '../models/import_profile.dart';
import '../models/loaded_pack.dart';
import '../models/mapping_input.dart';
import '../models/pack.dart';
import '../models/pack_report.dart';
import '../models/profile_export_request.dart';
import '../models/profile_import_report.dart';
import '../models/profile_import_request.dart';

part 'imports_client.g.dart';

@RestApi()
abstract class ImportsClient {
  factory ImportsClient(Dio dio, {String? baseUrl}) = _ImportsClient;

  /// The external references of one record, by source and id.
  ///
  /// [entity] - The key of the entity (`products`, `customers`).
  ///
  /// [recordId] - The record whose references are listed.
  @GET('/api/v1/external-refs')
  Future<List<ExternalRef>> listExternalRefs({
    @Query('entity') required String entity,
    @Query('record_id') required String recordId,
  });

  /// The sources in use for the external references of an entity, with a count each.
  ///
  /// Ordered by source without regard to case; at most the first 200.
  ///
  /// [entity] - The key of the entity (`products`, `customers`).
  @GET('/api/v1/external-refs/sources')
  Future<List<ExternalSource>> listExternalRefSources({
    @Query('entity') required String entity,
  });

  /// Removes one external reference; a later import may store the id again, for any record.
  @DELETE('/api/v1/external-refs/{id}')
  Future<void> deleteExternalRef({
    @Path('id') required String id,
  });

  /// The entities the caller may import, with their columns.
  ///
  /// [lookup] - Only list readable external-reference targets for a lookup.
  @GET('/api/v1/imports/entities')
  Future<List<ImportDescription>> listImportEntities({
    @Query('lookup') bool? lookup,
  });

  /// Exports the entity in import columns (CSV, XLSX or ODS). Requires read permission.
  /// Contact exports include people without an email and omit external references.
  /// Before re-import, omit those rows or supply their existing external source and ID and match by external ID.
  ///
  /// [format] - `csv` (default), `xlsx` or `ods`.
  @GET('/api/v1/imports/entities/{key}/export')
  Future<String> exportImportEntity({
    @Path('key') required String key,
    @Query('format') Format? format,
  });

  /// Uploads a file (CSV, XLSX or ODS, at most 50 MiB): the request body is the file itself. A file.
  /// of another type, or one that exceeds the archive limits, is refused and not stored.
  ///
  /// [filename] - The original file name.
  ///
  /// [body] - The raw bytes of a file.
  @POST('/api/v1/imports/files')
  Future<ImportFile> uploadImportFile({
    @Body() required File body,
    @Query('filename') String? filename,
  });

  /// The header, the number of rows and the first 20 rows of an uploaded file.
  ///
  /// [sheet] - The sheet to read; the first one when absent. Ignored for CSV.
  @GET('/api/v1/imports/files/{id}/preview')
  Future<ImportPreview> previewImportFile({
    @Path('id') required String id,
    @Query('sheet') String? sheet,
  });

  /// The distinct values of a column of an uploaded file, each with a label from another column:.
  /// what a screen needs to offer creating the records a file refers to before importing it.
  ///
  /// [sheet] - The sheet to read; the first one when absent. Ignored for CSV.
  ///
  /// [column] - The file column whose distinct values are answered (header compared trimmed and.
  /// case-insensitively).
  ///
  /// [label] - Another file column: each value gets the first non-empty cell of it on a row with that.
  /// value, e.g. a name to propose for a code.
  ///
  /// [groupByLabel] - Return one entry per distinct pair, including pairs whose label cell is empty.
  @GET('/api/v1/imports/files/{id}/values')
  Future<ColumnValues> importFileColumnValues({
    @Path('id') required String id,
    @Query('column') required String column,
    @Query('sheet') String? sheet,
    @Query('label') String? label,
    @Query('group_by_label') bool? groupByLabel,
  });

  /// The runs of the company, newest first: those of the entities the caller may read.
  ///
  /// [status] - Only jobs in this status.
  ///
  /// [limit] - Page size, 50 by default, at most 200.
  @GET('/api/v1/imports/jobs')
  Future<ImportJobPage> listImportJobs({
    @Query('status') String? status,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Starts an import. A file within the limits of one request runs now and the finished job is.
  /// returned (200); a larger one is queued for the worker (202).
  @POST('/api/v1/imports/jobs')
  Future<ImportJob> createImportJob({
    @Body() required CreateJob body,
  });

  /// One run with its progress and the first 100 errors.
  @GET('/api/v1/imports/jobs/{id}')
  Future<ImportJob> getImportJob({
    @Path('id') required String id,
  });

  /// Cancels a job that is still queued.
  @POST('/api/v1/imports/jobs/{id}/cancel')
  Future<ImportJob> cancelImportJob({
    @Path('id') required String id,
  });

  /// The errors of a run as CSV (`row`, `column`, `message`).
  @GET('/api/v1/imports/jobs/{id}/errors')
  Future<String> downloadImportErrors({
    @Path('id') required String id,
  });

  /// The saved mappings of the company, by name.
  ///
  /// [entity] - Only the mappings of this entity.
  @GET('/api/v1/imports/mappings')
  Future<List<ImportMapping>> listImportMappings({
    @Query('entity') String? entity,
  });

  /// Saves a mapping; an existing one with the same entity and name is replaced.
  @PUT('/api/v1/imports/mappings')
  Future<ImportMapping> saveImportMapping({
    @Body() required MappingInput body,
  });

  /// Deletes a saved mapping.
  @DELETE('/api/v1/imports/mappings/{id}')
  Future<void> deleteImportMapping({
    @Path('id') required String id,
  });

  /// The chosen saved mappings as an import profile: one JSON document with the mappings in full.
  /// (columns with their transforms and fixed values, row conditions, duplicate rule, matching) and.
  /// the definitions of exactly the custom fields their columns name (`cf_<key>`). It holds no ids,.
  /// no company, no user and no rows, so it can be kept with a project's files and imported into.
  /// another installation or company. A column that names a custom field without a definition is.
  /// listed under `warnings`. The answer is indented JSON, offered as a download. Needs.
  /// `imports.admin`, and for the definitions `custom_fields.admin` or the read permission of their.
  /// entity. A mapping of another company is a 404.
  @POST('/api/v1/imports/profiles/export')
  Future<ImportProfile> exportImportProfile({
    @Body() required ProfileExportRequest body,
  });

  /// Imports a profile into the caller's company, or with `dry_run` reports what an import would.
  /// do (the actions `would_create` and `would_replace`). All or nothing: when a custom field or a.
  /// mapping has the action `conflict`, nothing is stored, `applied` is false and the report says.
  /// why. A missing custom field is created; an existing one is never altered (another kind, or an.
  /// inactive field that a mapping uses, is a conflict; other differences are noted). A mapping is.
  /// checked as when it is saved here; one that is stored already and differs is replaced, skipped.
  /// or a conflict, as `on_existing_mapping` says. Needs `imports.admin`, and `custom_fields.admin`.
  /// when a custom field would be created (for a dry run too). A document that is not a profile, or.
  /// one of a newer version, is refused with 422.
  @POST('/api/v1/imports/profiles/import')
  Future<ProfileImportReport> importImportProfile({
    @Body() required ProfileImportRequest body,
  });

  /// The packs loaded into the company, each with its last version.
  @GET('/api/v1/packs')
  Future<List<LoadedPack>> listPacks();

  /// The configuration of the company as a pack file, to keep in a repository or to load into.
  /// another installation: every product family, price zone with its markups on supplier prices,.
  /// baseline item type, attribute definition, match rule and saved import mapping, the active.
  /// revision of every configurator in use, and the company's own document templates. Loading the file back into the same.
  /// company changes nothing. The answer is indented JSON with the keys in a fixed order, so two.
  /// exports can be compared line by line. Needs `imports.admin`, `products.read` and.
  /// `configurator.design`, `purchasing.read` when a configurator reads purchase prices, and.
  /// `purchasing.read` with `prices.write` when a zone has markups.
  ///
  /// [code] - The code of the pack: lowercase letters, digits, `.`, `_` and `-`.
  ///
  /// [name] - The name of the pack; the code when absent.
  ///
  /// [version] - The version of the pack; today's date (UTC, `2027-03-24`) when absent.
  @GET('/api/v1/packs/export')
  Future<Pack> exportPack({
    @Query('code') required String code,
    @Query('name') String? name,
    @Query('version') String? version,
  });

  /// Loads an integrator's pack: creates what is missing, updates what differs and leaves the rest.
  /// alone, so loading the same pack again changes nothing. A load is all or nothing: with one.
  /// refused item nothing is stored and the answer is 422 naming the problems. `dry_run=true`.
  /// stores nothing and always answers with the full report, problems included. Items that are no.
  /// longer in a pack are not removed. Needs `imports.admin`, plus `products.write` for families,.
  /// attribute definitions, baseline item types and match rules, `prices.write` for price zones.
  /// (with `purchasing.read` for their markups) and `configurator.design` for configurators. A.
  /// document that is not a pack (a part with an unknown name, a value of the wrong kind) is.
  /// refused with 422 too.
  ///
  /// [dryRun] - Check the pack and report what a load would do, without storing anything.
  @POST('/api/v1/packs/load')
  Future<PackReport> loadPack({
    @Body() required Pack body,
    @Query('dry_run') bool? dryRun,
  });
}

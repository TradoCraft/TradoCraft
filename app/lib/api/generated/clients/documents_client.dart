// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/document_template.dart';
import '../models/document_template_info.dart';
import '../models/document_template_input.dart';

part 'documents_client.g.dart';

@RestApi()
abstract class DocumentsClient {
  factory DocumentsClient(Dio dio, {String? baseUrl}) = _DocumentsClient;

  /// The document templates, each with whether the company has its own source for it.
  @GET('/api/v1/document-templates')
  Future<List<DocumentTemplateInfo>> listDocumentTemplates();

  /// One template with the source in use: the company's own, or the shipped file. The shipped.
  /// source is the place to start a template of one's own from.
  @GET('/api/v1/document-templates/{name}')
  Future<DocumentTemplate> getDocumentTemplate({
    @Path('name') required String name,
  });

  /// Gives the company its own source for a template. The next document of that kind is made.
  /// with it. Whether the source is good Typst shows only then: make a document to check.
  @PUT('/api/v1/document-templates/{name}')
  Future<DocumentTemplate> putDocumentTemplate({
    @Path('name') required String name,
    @Body() required DocumentTemplateInput body,
  });

  /// Removes the company's own source: its documents are made with the shipped template again.
  @DELETE('/api/v1/document-templates/{name}')
  Future<void> deleteDocumentTemplate({
    @Path('name') required String name,
  });
}

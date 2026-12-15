import 'package:dio/dio.dart';
import 'package:file_selector/file_selector.dart';
import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:path/path.dart' as p;
import 'package:share_plus/share_plus.dart';

import '../app/api.dart';
import '../features/field/offline/kv_store.dart';
import '../l10n/l10n.dart';
import 'app_icons.dart';
import 'csv_import_dialog.dart';
import 'file_export_platform.dart';

/// Key in [KvStore] where the folder of the last imported file is remembered.
const lastImportDirectoryKey = 'import.last_directory';

/// Opens a file dialog; replaced in tests.
typedef FileOpener = Future<XFile?> Function({
  List<XTypeGroup> acceptedTypeGroups,
  String? initialDirectory,
});

/// A file the person chose: its name and raw bytes.
typedef PickedFile = ({String name, Uint8List bytes});

/// Kept for the CSV-only users (the configurator tables).
typedef PickedCsv = PickedFile;

/// Lets the person choose a file; `null` when they cancel. Replaced in tests.
typedef CsvPicker = Future<PickedFile?> Function();

/// Saves or shares a file (the MIME type and the file type filter follow its extension: csv, xlsx,
/// ods, anything else is binary); `false` when the person cancelled. Replaced in tests. The name
/// says CSV for historical reasons: it saves every export, spreadsheets included.
typedef CsvSaver = Future<bool> Function(String filename, Uint8List bytes);

/// Runs an import (or only its dry run) of a CSV, XLSX or ODS file and reports what happened.
typedef CsvImporter = Future<ImportReport> Function(
  Uint8List bytes, {
  required bool dryRun,
});

/// Picks a CSV file only (the configurator tables).
final csvPickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickCsvFile(store: ref.read(kvStoreProvider)),
);

/// Picks a CSV, XLSX or ODS file for an import.
final importFilePickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickImportFile(store: ref.read(kvStoreProvider)),
);

/// Picks a JSON file (a tower configurator export).
final jsonPickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickJsonFile(store: ref.read(kvStoreProvider)),
);

/// Picks a Typst document template (`.typ`).
final typstPickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickFileWithRememberedDirectory(const [
        _typstTypes,
      ], store: ref.read(kvStoreProvider)),
);
final csvSaverProvider = Provider<CsvSaver>((_) => saveCsvFile);

const _typstTypes = XTypeGroup(
  label: 'Typst',
  extensions: ['typ', 'txt'],
  mimeTypes: ['text/plain'],
  uniformTypeIdentifiers: ['public.plain-text'],
);

const _csvTypes = XTypeGroup(
  label: 'CSV',
  extensions: ['csv'],
  mimeTypes: ['text/csv'],
  uniformTypeIdentifiers: ['public.comma-separated-values-text'],
);

const _xlsxTypes = XTypeGroup(
  label: 'Excel',
  extensions: ['xlsx', 'xlsm'],
  mimeTypes: [
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    'application/vnd.ms-excel.sheet.macroEnabled.12',
  ],
  uniformTypeIdentifiers: ['org.openxmlformats.spreadsheetml.sheet'],
);

const _odsTypes = XTypeGroup(
  label: 'OpenDocument',
  extensions: ['ods'],
  mimeTypes: ['application/vnd.oasis.opendocument.spreadsheet'],
  uniformTypeIdentifiers: ['org.oasis-open.opendocument.spreadsheet'],
);

const _jsonTypes = XTypeGroup(
  label: 'JSON',
  extensions: ['json'],
  mimeTypes: ['application/json'],
  uniformTypeIdentifiers: ['public.json'],
);

/// The spreadsheet and CSV types an import accepts.
const importFileTypes = [_csvTypes, _xlsxTypes, _odsTypes];

/// Opens the file picker for [types], starting in the folder remembered in [store] (if it still
/// exists) and saving the chosen file's folder back to [store].
Future<PickedFile?> pickFileWithRememberedDirectory(
  List<XTypeGroup> types, {
  KvStore? store,
  FileOpener? opener,
  Future<bool> Function(String path)? dirExists,
}) async {
  String? initialDirectory;
  if (!kIsWeb && store != null) {
    final saved = await store.get(lastImportDirectoryKey);
    if (saved != null &&
        saved.isNotEmpty &&
        await (dirExists ?? directoryExists)(saved)) {
      initialDirectory = saved;
    }
  }
  final f = await (opener ?? openFile)(
    acceptedTypeGroups: types,
    initialDirectory: initialDirectory,
  );
  if (f == null) return null;
  if (!kIsWeb && store != null && f.path.isNotEmpty) {
    final dir = p.dirname(f.path);
    if (dir.isNotEmpty && dir != '.') {
      try {
        await store.set(lastImportDirectoryKey, dir);
      } catch (_) {
        // Remembering the folder is best-effort; still return the chosen file.
      }
    }
  }
  return (name: f.name, bytes: await f.readAsBytes());
}

Future<PickedFile?> pickCsvFile({KvStore? store}) =>
    pickFileWithRememberedDirectory(const [_csvTypes], store: store);

Future<PickedFile?> pickJsonFile({KvStore? store}) =>
    pickFileWithRememberedDirectory(const [_jsonTypes], store: store);

Future<PickedFile?> pickImportFile({KvStore? store}) =>
    pickFileWithRememberedDirectory(importFileTypes, store: store);

/// MIME type of a file we save, from its extension.
String mimeTypeFor(String filename) {
  final ext = filename.contains('.')
      ? filename.split('.').last.toLowerCase()
      : '';
  return switch (ext) {
    'csv' => 'text/csv',
    'xlsx' =>
      'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    'ods' => 'application/vnd.oasis.opendocument.spreadsheet',
    'json' => 'application/json',
    'typ' => 'text/plain',
    'pdf' => 'application/pdf',
    _ => 'application/octet-stream',
  };
}

List<XTypeGroup> _saveTypesFor(String filename) {
  final ext = filename.contains('.')
      ? filename.split('.').last.toLowerCase()
      : '';
  return switch (ext) {
    'csv' => const [_csvTypes],
    'xlsx' => const [_xlsxTypes],
    'ods' => const [_odsTypes],
    _ => const [],
  };
}

/// Shares a file; replaced in tests.
typedef ShareFn = Future<ShareResult> Function(ShareParams params);

/// Opens the share sheet. `true` only when the share is confirmed; a dismissed sheet or an
/// unavailable result (the platform cannot say whether it happened) is not a confirmed save.
Future<bool> shareCsvFile(XFile file, String filename, {ShareFn? share}) async {
  final r = await (share ?? SharePlus.instance.share)(
    ShareParams(files: [file], fileNameOverrides: [filename]),
  );
  return r.status == ShareResultStatus.success;
}

/// Browser: a download. Android and iOS: the share sheet (there is no save dialog there).
/// Desktop: written to the Downloads folder (a "save as" dialog only if it cannot be found).
Future<bool> saveCsvFile(String filename, Uint8List bytes) async {
  final file = XFile.fromData(
    bytes,
    mimeType: mimeTypeFor(filename),
    name: filename,
  );
  if (kIsWeb) {
    await file.saveTo(filename);
    return true;
  }
  switch (defaultTargetPlatform) {
    case TargetPlatform.android:
    case TargetPlatform.iOS:
      return shareCsvFile(file, filename);
    default:
      // Desktop: straight into the Downloads folder, never over an existing file.
      final folder = await defaultDownloadsFolder();
      if (folder != null) {
        await writeUnique(folder, filename, bytes);
        return true;
      }
      final target = await getSaveLocation(
        suggestedName: filename,
        acceptedTypeGroups: _saveTypesFor(filename),
      );
      if (target == null) return false;
      await file.saveTo(target.path);
      return true;
  }
}

/// Posts the file as raw bytes (`application/octet-stream`); the server detects CSV, XLSX or ODS
/// from the content. A 422 carries the [ImportReport] with the row errors; it is returned like any
/// report so the caller shows the errors. Other failures are thrown.
Future<ImportReport> postImportFile(
  Dio dio,
  String path,
  Uint8List bytes, {
  required bool dryRun,
}) async {
  try {
    final res = await dio.post<Map<String, dynamic>>(
      path,
      data: bytes,
      queryParameters: {'dry_run': dryRun},
      options: Options(contentType: 'application/octet-stream'),
    );
    return ImportReport.fromJson(res.data!);
  } on DioException catch (e) {
    final data = e.response?.data;
    if (e.response?.statusCode == 422 &&
        data is Map &&
        data['errors'] is List) {
      return ImportReport.fromJson(Map<String, Object?>.from(data));
    }
    rethrow;
  }
}

/// "Import and export" menu for a list page: export as CSV, Excel or OpenDocument (needs
/// [canExport]) and import from such a file (needs [canImport]).
/// Renders nothing when neither is allowed.
class CsvMenu extends ConsumerWidget {
  const CsvMenu({
    super.key,
    required this.entity,
    required this.exportPath,
    required this.fileStem,
    required this.importer,
    required this.canExport,
    required this.canImport,
    required this.onImported,
    this.wizardEntity,
  });

  /// The key of the entity in the import wizard (Administration → Import), e.g. `products`.
  /// With it and `imports.admin`, the menu offers the wizard, where a file's own columns are
  /// mapped, next to the re-import of an exported file.
  final String? wizardEntity;

  /// Plural name of what is transferred, for titles ("customers").
  final String entity;
  final String exportPath;

  /// File name without extension; the format adds `.csv`, `.xlsx` or `.ods`.
  final String fileStem;
  final CsvImporter importer;
  final bool canExport;
  final bool canImport;
  final VoidCallback onImported;

  Future<void> _export(
    BuildContext context,
    WidgetRef ref,
    Format format,
  ) async {
    final messenger = ScaffoldMessenger.of(context);
    final l = context.l10n;
    try {
      final filename = '$fileStem.${format.json}';
      final bytes = await downloadBytes(
        ref.read(dioProvider),
        exportPath,
        queryParameters: {'format': format.json},
      );
      final saved = await ref.read(csvSaverProvider)(
        filename,
        Uint8List.fromList(bytes),
      );
      if (saved) {
        messenger.showSnackBar(
          SnackBar(content: Text(l.csvExported(filename))),
        );
      }
    } catch (e) {
      messenger.showSnackBar(
        SnackBar(content: Text(l.csvExportFailed(errorMessage(e)))),
      );
    }
  }

  Future<void> _import(BuildContext context, {String? wizard}) async {
    await showDialog<bool>(
      context: context,
      builder: (_) => CsvImportDialog(
        entity: entity,
        importer: importer,
        onOpenWizard: wizard == null
            ? null
            : () => openImportWizard(context, wizard),
        onImported: onImported,
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (!canExport && !canImport) return const SizedBox.shrink();
    final l = context.l10n;
    final wizard = canImport && can(ref, 'imports.admin') ? wizardEntity : null;
    return PopupMenuButton<String>(
      tooltip: l.csvMenu,
      icon: const Icon(AppIcons.moreVert),
      onSelected: (v) => switch (v) {
        'csv' => _export(context, ref, Format.csv),
        'xlsx' => _export(context, ref, Format.xlsx),
        'ods' => _export(context, ref, Format.ods),
        'wizard' => openImportWizard(context, wizard!),
        _ => _import(context, wizard: wizard),
      },
      itemBuilder: (_) => [
        if (canExport) ...[
          for (final (value, label) in [
            ('csv', l.csvExportCsv),
            ('xlsx', l.csvExportXlsx),
            ('ods', l.csvExportOds),
          ])
            PopupMenuItem(
              value: value,
              child: ListTile(
                leading: const Icon(AppIcons.fileDownload),
                title: Text(label),
              ),
            ),
        ],
        if (wizard != null)
          PopupMenuItem(
            key: const ValueKey('csv-import-wizard'),
            value: 'wizard',
            child: ListTile(
              leading: const Icon(AppIcons.fileUpload),
              title: Text(l.csvImportWizard),
              subtitle: Text(l.csvImportWizardHint),
            ),
          ),
        if (canImport)
          PopupMenuItem(
            key: const ValueKey('csv-import'),
            value: 'import',
            child: ListTile(
              leading: const Icon(AppIcons.fileUpload),
              title: Text(l.csvReimport),
              subtitle: Text(l.csvReimportHint),
            ),
          ),
      ],
    );
  }
}

/// Opens Administration → Import with [entity] chosen, where the columns of any file are mapped.
void openImportWizard(BuildContext context, String entity) {
  GoRouter.maybeOf(context)?.go(
    Uri(
      path: '/admin',
      queryParameters: {'tab': 'import', 'entity': entity},
    ).toString(),
  );
}

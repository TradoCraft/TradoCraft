import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/csv_transfer.dart';
import '../../shared/format.dart';

/// The largest pack the server takes (ADR 0114).
const maxPackBytes = 50 * 1024 * 1024;

final loadedPacksProvider = FutureProvider.autoDispose<List<LoadedPack>>(
  (ref) => ref.watch(apiProvider).imports.listPacks(),
);

/// Loads a pack, or with [dryRun] only reports what a load would do. The pack goes as the
/// document the integrator wrote, not through the generated model: the server decides what a
/// pack may hold, so a part this app does not know yet is neither dropped nor refused here.
Future<PackReport> loadPack(
  Dio dio,
  Map<String, dynamic> document, {
  required bool dryRun,
}) async {
  final res = await dio.post<Map<String, dynamic>>(
    '/api/v1/packs/load',
    data: document,
    queryParameters: {'dry_run': dryRun},
  );
  return PackReport.fromJson(res.data!);
}

/// The configuration of the company as a pack file: the bytes as the server wrote them, indented
/// and in a fixed order, ready to be saved.
Future<Uint8List> exportPack(
  Dio dio, {
  required String code,
  String name = '',
  String version = '',
}) async => Uint8List.fromList(
  await downloadBytes(
    dio,
    '/api/v1/packs/export',
    queryParameters: {
      'code': code,
      if (name.isNotEmpty) 'name': name,
      if (version.isNotEmpty) 'version': version,
    },
  ),
);

/// The sentence for a failed export. The file is asked for as bytes, so the server's
/// `{error, message}` arrives as bytes too and is read here.
String exportErrorMessage(Object error) {
  if (error is DioException) {
    final data = error.response?.data;
    if (data is List<int>) {
      try {
        final body = jsonDecode(utf8.decode(data));
        if (body is Map && body['message'] is String) {
          return body['message'] as String;
        }
      } on FormatException {
        // Not the API's error body: the general sentence below.
      }
    }
  }
  return errorMessage(error);
}

/// The name of an exported file: `site-7.json`, or `site.json` without a version. Whatever could
/// not be part of a file name becomes `-`.
String packFilename(String code, String version) {
  String safe(String text) =>
      text.trim().replaceAll(RegExp(r'[^A-Za-z0-9._-]'), '-');
  final v = safe(version);
  return v.isEmpty ? '${safe(code)}.json' : '${safe(code)}-$v.json';
}

/// The items worth reading: the problems first, then what is new or changed, each group in the
/// order of the pack. Unchanged items are only counted.
List<PackItem> listedPackItems(PackReport r) => [
  for (final i in r.items)
    if (i.outcome == PackOutcome.error) i,
  for (final i in r.items)
    if (i.outcome != PackOutcome.error && i.outcome != PackOutcome.unchanged) i,
];

/// Administration, tab "Packs" (ADR 0114, `imports.admin`): choose an integrator's pack file, see
/// what a load would do, load it, and see which packs the company holds.
class PacksPage extends ConsumerStatefulWidget {
  const PacksPage({super.key});

  @override
  ConsumerState<PacksPage> createState() => _PacksPageState();
}

class _PacksPageState extends ConsumerState<PacksPage> {
  String? _file;
  Map<String, dynamic>? _document;
  PackReport? _report;
  String? _error;
  bool _busy = false;

  final _exportCode = TextEditingController();
  final _exportName = TextEditingController();
  final _exportVersion = TextEditingController();
  String? _exportError;
  bool _exporting = false;

  @override
  void dispose() {
    _exportCode.dispose();
    _exportName.dispose();
    _exportVersion.dispose();
    super.dispose();
  }

  Future<void> _export() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final code = _exportCode.text.trim();
    final version = _exportVersion.text.trim();
    // Read now: the file is still saved when the page has closed while the export ran.
    final save = ref.read(csvSaverProvider);
    setState(() {
      _exporting = true;
      _exportError = null;
    });
    try {
      final bytes = await exportPack(
        ref.read(dioProvider),
        code: code,
        name: _exportName.text.trim(),
        version: version,
      );
      final file = packFilename(code, version);
      if (await save(file, bytes)) {
        messenger.showSnackBar(
          SnackBar(content: Text(l.packExportSaved(file))),
        );
      }
    } catch (e) {
      if (mounted) setState(() => _exportError = exportErrorMessage(e));
    } finally {
      if (mounted) setState(() => _exporting = false);
    }
  }

  Future<void> _choose() async {
    final l = context.l10n;
    final PickedFile? picked;
    try {
      picked = await ref.read(jsonPickerProvider)();
    } catch (_) {
      if (mounted) setState(() => _error = l.csvReadFailed);
      return;
    }
    if (picked == null || !mounted) return;
    final chosen = picked;
    setState(() {
      _file = chosen.name;
      _document = null;
      _report = null;
      _error = null;
    });
    if (chosen.bytes.length > maxPackBytes) {
      setState(() => _error = l.packTooLarge);
      return;
    }
    Object? decoded;
    try {
      decoded = jsonDecode(utf8.decode(chosen.bytes));
    } on FormatException {
      setState(() => _error = l.packNotJson);
      return;
    }
    if (decoded is! Map<String, dynamic>) {
      setState(() => _error = l.packNotObject);
      return;
    }
    _document = decoded;
    await _run(dryRun: true);
  }

  /// A check stores nothing; a load does, and then the list of packs is read again.
  Future<void> _run({required bool dryRun}) async {
    final document = _document;
    if (document == null) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final report = await loadPack(
        ref.read(dioProvider),
        document,
        dryRun: dryRun,
      );
      if (!mounted) return;
      setState(() => _report = report);
      if (report.applied) ref.invalidate(loadedPacksProvider);
    } catch (e) {
      // The report of the check no longer holds: the server's sentence takes its place.
      if (mounted) {
        setState(() {
          _report = null;
          _error = errorMessage(e);
        });
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final report = _report;
    final loaded = ref.watch(loadedPacksProvider);
    return Align(
      alignment: Alignment.topCenter,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 960),
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(l.packHelp),
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerLeft,
              child: FilledButton.icon(
                key: const ValueKey('pack-choose'),
                onPressed: _busy ? null : _choose,
                icon: const Icon(AppIcons.fileUpload),
                label: Text(_file == null ? l.packChoose : l.packChooseOther),
              ),
            ),
            if (_busy) ...[
              const SizedBox(height: 12),
              const LinearProgressIndicator(),
            ],
            if (_error case final error?) ...[
              const SizedBox(height: 12),
              Semantics(
                liveRegion: true,
                child: Text(
                  _file == null ? error : '$_file: $error',
                  key: const ValueKey('pack-error'),
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
            ],
            if (report != null) ...[
              const SizedBox(height: 12),
              _Report(report: report, file: _file ?? ''),
              if (!report.applied) ...[
                const SizedBox(height: 12),
                Align(
                  alignment: Alignment.centerLeft,
                  child: FilledButton(
                    key: const ValueKey('pack-load'),
                    onPressed: _busy || report.errors > 0
                        ? null
                        : () => _run(dryRun: false),
                    child: Text(l.packLoad),
                  ),
                ),
              ],
            ],
            const SizedBox(height: 24),
            Semantics(
              header: true,
              child: Text(
                l.packLoadedTitle,
                style: theme.textTheme.titleMedium,
              ),
            ),
            const SizedBox(height: 8),
            loaded.when(
              loading: () => const LinearProgressIndicator(),
              error: (e, _) => Text(errorMessage(e)),
              data: (list) => list.isEmpty
                  ? Text(l.packNoneLoaded)
                  : Column(
                      children: [
                        for (final p in list)
                          Card(
                            key: ValueKey('pack-loaded-${p.code}'),
                            margin: const EdgeInsets.only(bottom: 8),
                            child: ListTile(
                              title: Text(p.name),
                              subtitle: Text(
                                '${l.packLoadedLine(p.code, p.version, date(p.loadedAt.toLocal()))}\n'
                                '${l.packLastLoad(p.created, p.updated, p.unchanged)}',
                              ),
                              isThreeLine: true,
                            ),
                          ),
                      ],
                    ),
            ),
            const SizedBox(height: 24),
            Semantics(
              header: true,
              child: Text(
                l.packExportTitle,
                style: theme.textTheme.titleMedium,
              ),
            ),
            const SizedBox(height: 8),
            Text(l.packExportHelp),
            const SizedBox(height: 12),
            Wrap(
              spacing: 12,
              runSpacing: 12,
              children: [
                for (final (key, controller, label, max) in [
                  ('pack-export-code', _exportCode, l.packExportCode, 60),
                  ('pack-export-name', _exportName, l.packExportName, 200),
                  (
                    'pack-export-version',
                    _exportVersion,
                    l.packExportVersion,
                    40,
                  ),
                ])
                  SizedBox(
                    width: 300,
                    child: TextField(
                      key: ValueKey(key),
                      controller: controller,
                      enabled: !_exporting,
                      maxLength: max,
                      decoration: InputDecoration(
                        labelText: label,
                        counterText: '',
                      ),
                      onChanged: (_) => setState(() {}),
                    ),
                  ),
              ],
            ),
            if (_exportError case final error?) ...[
              const SizedBox(height: 12),
              Semantics(
                liveRegion: true,
                child: Text(
                  error,
                  key: const ValueKey('pack-export-error'),
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
            ],
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerLeft,
              child: FilledButton.icon(
                key: const ValueKey('pack-export'),
                onPressed: _exporting || _exportCode.text.trim().isEmpty
                    ? null
                    : _export,
                icon: const Icon(AppIcons.fileDownload),
                label: Text(l.packExport),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _Report extends StatelessWidget {
  const _Report({required this.report, required this.file});
  final PackReport report;
  final String file;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final r = report;
    final items = listedPackItems(r);
    final verdict = r.applied
        ? l.packWasLoaded
        : r.errors > 0
        ? l.packHasProblems
        : r.created + r.updated == 0
        ? l.packInPlace
        : l.packCanLoad;
    String kind(PackItemKind k) => switch (k) {
      PackItemKind.productFamily => l.packKindFamily,
      PackItemKind.priceZone => l.packKindZone,
      PackItemKind.baselineItemType => l.packKindBaselineType,
      PackItemKind.attributeDefinition => l.packKindAttribute,
      PackItemKind.matchRule => l.packKindMatchRule,
      PackItemKind.zoneMarkups => l.packKindZoneMarkups,
      PackItemKind.importMapping => l.packKindMapping,
      PackItemKind.configurator => l.packKindConfigurator,
      PackItemKind.documentTemplate => l.packKindDocumentTemplate,
      PackItemKind.$unknown => '',
    };
    String outcome(PackOutcome o) => switch (o) {
      PackOutcome.created => l.packOutcomeCreated,
      PackOutcome.updated => l.packOutcomeUpdated,
      PackOutcome.unchanged => l.packOutcomeUnchanged,
      PackOutcome.error => l.packOutcomeError,
      PackOutcome.$unknown => '',
    };
    return Card(
      key: const ValueKey('pack-report'),
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(r.pack.name, style: theme.textTheme.titleMedium),
            Text(
              l.packSubtitle(r.pack.code, r.pack.version, file),
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Semantics(
              liveRegion: true,
              child: Text(
                verdict,
                key: const ValueKey('pack-verdict'),
                style: r.errors > 0
                    ? TextStyle(color: theme.colorScheme.error)
                    : null,
              ),
            ),
            Text(
              l.packCounts(r.created, r.updated, r.unchanged, r.errors),
              key: const ValueKey('pack-counts'),
              style: theme.textTheme.bodySmall,
            ),
            for (final (n, i) in items.indexed)
              ListTile(
                key: ValueKey('pack-item-$n-${i.kind.json}-${i.key}'),
                dense: true,
                contentPadding: EdgeInsets.zero,
                leading: Icon(
                  i.outcome == PackOutcome.error
                      ? AppIcons.error
                      : i.outcome == PackOutcome.created
                      ? Icons.add
                      : Icons.edit_outlined,
                  color: i.outcome == PackOutcome.error
                      ? theme.colorScheme.error
                      : null,
                  semanticLabel: outcome(i.outcome),
                ),
                title: Text('${kind(i.kind)}: ${i.key}'),
                subtitle: Text(
                  i.message == null
                      ? outcome(i.outcome)
                      : '${outcome(i.outcome)}: ${i.message}',
                ),
              ),
            if (items.isNotEmpty && r.unchanged > 0)
              Text(
                l.packUnchangedHidden(r.unchanged),
                style: theme.textTheme.bodySmall,
              ),
          ],
        ),
      ),
    );
  }
}

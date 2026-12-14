import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/csv_transfer.dart';
import '../../shared/format.dart';

/// The largest request the server takes.
const maxPackBytes = 2 * 1024 * 1024;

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

/// The items worth reading: the problems first, then what is new or changed, each group in the
/// order of the pack. Unchanged items are only counted.
List<PackItem> listedPackItems(PackReport r) => [
  for (final i in r.items)
    if (i.outcome == PackOutcome.error) i,
  for (final i in r.items)
    if (i.outcome != PackOutcome.error && i.outcome != PackOutcome.unchanged) i,
];

/// Administration, tab "Packs" (ADR 0112, `imports.admin`): choose an integrator's pack file, see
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

  Future<void> _choose() async {
    final l = context.l10n;
    final picked = await ref.read(jsonPickerProvider)();
    if (picked == null || !mounted) return;
    setState(() {
      _file = picked.name;
      _document = null;
      _report = null;
      _error = null;
    });
    if (picked.bytes.length > maxPackBytes) {
      setState(() => _error = l.packTooLarge);
      return;
    }
    Object? decoded;
    try {
      decoded = jsonDecode(utf8.decode(picked.bytes));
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
      PackItemKind.attributeDefinition => l.packKindAttribute,
      PackItemKind.importMapping => l.packKindMapping,
      PackItemKind.configurator => l.packKindConfigurator,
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
            for (final i in items)
              ListTile(
                key: ValueKey('pack-item-${i.kind.json}-${i.key}'),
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

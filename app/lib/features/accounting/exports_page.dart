import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart' as fmt;
import 'accounting_repository.dart';

/// The filters of the next export: entry dates and journal ids, sorted and comma separated
/// (empty: every journal), so equal filters give the same key.
typedef ExportFilters = ({DateTime? from, DateTime? to, String journals});

/// What the next export with these filters would take.
final pendingExportProvider = FutureProvider.autoDispose
    .family<PendingExport, ExportFilters>(
      (ref, f) => ref
          .watch(apiProvider)
          .accounting
          .pending(
            from: f.from,
            to: f.to,
            journalId: f.journals.isEmpty ? null : f.journals,
          ),
    );

/// The exports made, newest first.
final ledgerExportsProvider = FutureProvider.autoDispose<List<LedgerExport>>(
  (ref) => ref.watch(apiProvider).accounting.listExports(),
);

final _exportJournalsProvider = FutureProvider.autoDispose<List<Journal>>(
  (ref) => ref.watch(journalRepositoryProvider).all(),
);

/// The export of posted entries to the accounting package (ADR 0129): what the next export takes,
/// the button that makes it (`accounting.post`), and the earlier exports to download again.
class ExportsPage extends ConsumerStatefulWidget {
  const ExportsPage({super.key});

  @override
  ConsumerState<ExportsPage> createState() => _ExportsPageState();
}

class _ExportsPageState extends ConsumerState<ExportsPage> {
  DateTime? _from;
  DateTime? _to;
  final Set<String> _journals = {};
  String _format = 'csv';
  bool _busy = false;

  ExportFilters get _filters =>
      (from: _from, to: _to, journals: (_journals.toList()..sort()).join(','));

  bool get _canExport => (ref.read(meProvider).value?.permissions ?? const [])
      .contains('accounting.post');

  Future<void> _pick({required bool from}) async {
    final picked = await showDatePicker(
      context: context,
      initialDate: (from ? _from : _to) ?? fmt.businessToday(),
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (picked == null || !mounted) return;
    setState(() => from ? _from = picked : _to = picked);
  }

  Future<void> _export() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    LedgerExport? made;
    setState(() => _busy = true);
    final ok = await runAction(context, () async {
      made = await ref
          .read(apiProvider)
          .accounting
          .createExport(
            body: ExportInput(
              format: _format,
              from: _from,
              to: _to,
              journalIds: _journals.isEmpty ? null : _journals.toList(),
            ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    ref.invalidate(pendingExportProvider);
    ref.invalidate(ledgerExportsProvider);
    final m = made;
    if (!ok || m == null) return;
    messenger.showSnackBar(
      SnackBar(content: Text(l.accExportDone(m.number, m.entries))),
    );
    await _download(m);
  }

  Future<void> _download(LedgerExport e) => runAction(context, () async {
    final bytes = await downloadBytes(
      ref.read(dioProvider),
      '/api/v1/accounting/exports/${e.id}/file',
    );
    if (!mounted) return;
    await saveExport(context, ref, e.filename, Uint8List.fromList(bytes));
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final journals = ref.watch(_exportJournalsProvider).value ?? const [];
    final pending = ref.watch(pendingExportProvider(_filters));
    final exports = ref.watch(ledgerExportsProvider);
    String show(DateTime? d) => d == null ? '…' : fmt.date(d);
    final count = pending.value?.entries ?? 0;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.accExportHint),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            SegmentedButton<String>(
              key: const ValueKey('acc-export-format'),
              showSelectedIcon: false,
              segments: const [
                ButtonSegment(value: 'csv', label: Text('CSV')),
                ButtonSegment(value: 'xml', label: Text('XML')),
              ],
              selected: {_format},
              onSelectionChanged: (v) => setState(() => _format = v.first),
            ),
            OutlinedButton.icon(
              key: const ValueKey('acc-export-from'),
              icon: const Icon(Icons.event, size: 18),
              label: Text('${l.from}: ${show(_from)}'),
              onPressed: () => _pick(from: true),
            ),
            OutlinedButton.icon(
              key: const ValueKey('acc-export-to'),
              icon: const Icon(Icons.event, size: 18),
              label: Text('${l.to}: ${show(_to)}'),
              onPressed: () => _pick(from: false),
            ),
            if (_from != null || _to != null)
              TextButton(
                onPressed: () => setState(() {
                  _from = null;
                  _to = null;
                }),
                child: Text(l.clear),
              ),
          ],
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            FilterChip(
              key: const ValueKey('acc-export-all-journals'),
              label: Text(l.accExportAllJournals),
              selected: _journals.isEmpty,
              onSelected: (_) => setState(_journals.clear),
            ),
            for (final j in journals)
              FilterChip(
                key: ValueKey('acc-export-journal-${j.code}'),
                label: Text(j.code),
                tooltip: j.name,
                selected: _journals.contains(j.id),
                onSelected: (on) => setState(
                  () => on ? _journals.add(j.id) : _journals.remove(j.id),
                ),
              ),
          ],
        ),
        const SizedBox(height: 12),
        pending.when(
          data: (p) => Text(
            p.entries == 0
                ? l.accExportNothing
                : l.accExportPending(p.entries, fmt.number(p.total)),
            key: const ValueKey('acc-export-pending'),
          ),
          loading: () => const LinearProgressIndicator(),
          error: (e, _) => Text(errorMessage(e)),
        ),
        const SizedBox(height: 8),
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: FilledButton.icon(
            key: const ValueKey('acc-export-run'),
            icon: const Icon(Icons.file_download_outlined),
            label: Text(l.accExportRun),
            onPressed: _busy || count == 0 || !_canExport ? null : _export,
          ),
        ),
        const Divider(height: 32),
        Text(l.accExports, style: Theme.of(context).textTheme.titleMedium),
        exports.when(
          data: (list) => list.isEmpty
              ? Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.accExportNone),
                )
              : Column(
                  children: [
                    for (final e in list)
                      ListTile(
                        key: ValueKey('acc-export-${e.number}'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(
                          '${l.accExportNumber(e.number)} · ${e.format.toUpperCase()}',
                        ),
                        subtitle: Text(
                          l.accExportLine(
                            e.entries,
                            fmt.number(e.total),
                            e.createdByName,
                            fmt.date(e.createdAt.toLocal()),
                          ),
                        ),
                        trailing: IconButton(
                          key: ValueKey('acc-export-download-${e.number}'),
                          icon: const Icon(Icons.download),
                          tooltip: l.accExportDownload,
                          onPressed: () => _download(e),
                        ),
                      ),
                  ],
                ),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}

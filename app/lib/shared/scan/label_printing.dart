import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart' show errorMessage;
import '../../l10n/l10n.dart';
import '../file_export.dart';
import 'scan_repository.dart';

/// Asks for a label size and saves the PDF of labels for [items] (ADR 0124): `(kind, id,
/// copies)`, kind one of `location`, `lot`, `serial_unit`, `product`.
Future<void> printLabels(
  BuildContext context,
  WidgetRef ref,
  List<({String kind, String id, int copies})> items, {
  String fileName = 'labels.pdf',
}) async {
  final l = context.l10n;
  final size = await showDialog<String>(
    context: context,
    builder: (context) => SimpleDialog(
      title: Text(l.labelsSize),
      children: [
        for (final s in labelSizes)
          SimpleDialogOption(
            key: ValueKey('label-size-$s'),
            onPressed: () => Navigator.pop(context, s),
            child: Text(
              s == 'a4' ? l.labelsSizeSheet : '${s.replaceAll('x', ' × ')} mm',
            ),
          ),
      ],
    ),
  );
  if (size == null || !context.mounted) return;
  final messenger = ScaffoldMessenger.of(context);
  // Codes become part of the name: whatever could not be part of a file name becomes `-`.
  final safe = fileName.replaceAll(RegExp(r'[^A-Za-z0-9._-]'), '-');
  final batches = labelBatches(items);
  try {
    for (final (i, batch) in batches.indexed) {
      final bytes = await ref
          .read(scanRepositoryProvider)
          .labels(batch, size: size);
      if (!context.mounted) return;
      final name = batches.length == 1
          ? safe
          : safe.endsWith('.pdf')
          ? '${safe.substring(0, safe.length - 4)}-${i + 1}.pdf'
          : '$safe-${i + 1}';
      await saveExport(context, ref, name, bytes);
      if (!context.mounted) return;
    }
  } catch (e) {
    messenger.showSnackBar(SnackBar(content: Text(errorMessage(e))));
  }
}

/// The most labels the server prints in one request.
const maxLabelsPerRequest = 1000;

/// [items] in requests of at most [maxLabelsPerRequest] labels each (counting the copies).
List<List<({String kind, String id, int copies})>> labelBatches(
  List<({String kind, String id, int copies})> items,
) {
  final batches = <List<({String kind, String id, int copies})>>[];
  var current = <({String kind, String id, int copies})>[];
  var total = 0;
  for (final item in items) {
    if (current.isNotEmpty && total + item.copies > maxLabelsPerRequest) {
      batches.add(current);
      current = [];
      total = 0;
    }
    current.add(item);
    total += item.copies;
  }
  if (current.isNotEmpty) batches.add(current);
  return batches;
}

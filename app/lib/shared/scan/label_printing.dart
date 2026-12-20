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
  try {
    final bytes = await ref
        .read(scanRepositoryProvider)
        .labels(items, size: size);
    if (!context.mounted) return;
    await saveExport(context, ref, fileName, bytes);
  } catch (e) {
    messenger.showSnackBar(SnackBar(content: Text(errorMessage(e))));
  }
}

import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/csv_transfer.dart';
import 'import_wizard.dart';
import 'imports_api.dart';
import 'job_widgets.dart' show entityLabel;

/// Most mappings in one profile (ADR 0122).
const maxProfileMappings = 100;

/// The name of an exported file: `<name>.import-profile.json`. Whatever could not be part of a
/// file name becomes `-`.
String profileFilename(String name) {
  final safe = name.trim().replaceAll(RegExp(r'[^A-Za-z0-9._-]'), '-');
  final stem = safe.replaceAll(RegExp(r'^[-.]+|[-.]+$'), '');
  return '${stem.isEmpty ? 'profile' : stem}.import-profile.json';
}

/// The document in a chosen file, or null when it is not JSON at all. Only "is it a JSON object"
/// is decided in the app; what a profile may hold is the server's answer.
Object? decodeProfile(Uint8List bytes) {
  try {
    return jsonDecode(utf8.decode(bytes));
  } on FormatException {
    return null;
  }
}

/// What the export noticed, from the profile it wrote.
List<String> profileWarnings(Uint8List bytes) {
  final doc = decodeProfile(bytes);
  if (doc is! Map || doc['warnings'] is! List) return const [];
  return [
    for (final w in doc['warnings'] as List)
      if (w is String) w,
  ];
}

/// The saved mappings in the order of the checklist: by entity, then by name.
List<ImportMapping> orderedMappings(
  AppLocalizations l,
  List<ImportMapping> list,
) {
  String key(ImportMapping m) =>
      '${entityLabel(l, m.entity).toLowerCase()}\u0000${m.name.toLowerCase()}';
  return [...list]..sort((a, b) => key(a).compareTo(key(b)));
}

/// Whether the person has something to choose: a stored mapping differs from the profile's.
bool profileHasExistingChoice(ProfileImportReport r) => r.mappings.any(
  (m) => m.exists && m.action != ProfileMappingAction.unchanged,
);

String _fieldAction(AppLocalizations l, ProfileFieldAction a) => switch (a) {
  ProfileFieldAction.created => l.impProfCreated,
  ProfileFieldAction.unchanged => l.impProfExists,
  ProfileFieldAction.wouldCreate => l.impProfWouldCreate,
  _ => l.impProfConflict,
};

String _mappingAction(AppLocalizations l, ProfileMappingAction a) =>
    switch (a) {
      ProfileMappingAction.created => l.impProfCreated,
      ProfileMappingAction.replaced => l.impProfReplaced,
      ProfileMappingAction.skipped => l.impProfSkipped,
      ProfileMappingAction.unchanged => l.impProfUnchanged,
      ProfileMappingAction.wouldCreate => l.impProfWouldCreate,
      ProfileMappingAction.wouldReplace => l.impProfWouldReplace,
      _ => l.impProfConflict,
    };

/// What the report means for the person, in one sentence.
String profileVerdict(AppLocalizations l, ProfileImportReport r) {
  if (r.applied) return l.impProfVerdictApplied;
  if (r.conflicts > 0) return l.impProfVerdictConflicts;
  final changes =
      r.customFields.any((f) => f.action == ProfileFieldAction.wouldCreate) ||
      r.mappings.any(
        (m) =>
            m.action == ProfileMappingAction.wouldCreate ||
            m.action == ProfileMappingAction.wouldReplace,
      );
  return changes ? l.impProfVerdictReady : l.impProfVerdictNothing;
}

Future<void> showExportProfileDialog(BuildContext context) => showDialog<void>(
  context: context,
  builder: (_) => const ExportProfileDialog(),
);

Future<void> showImportProfileDialog(BuildContext context) => showDialog<void>(
  context: context,
  builder: (_) => const ImportProfileDialog(),
);

/// Chooses saved mappings of any entity and saves them, with the additional fields they use, as
/// one profile file.
class ExportProfileDialog extends ConsumerStatefulWidget {
  const ExportProfileDialog({super.key});

  @override
  ConsumerState<ExportProfileDialog> createState() =>
      _ExportProfileDialogState();
}

class _ExportProfileDialogState extends ConsumerState<ExportProfileDialog> {
  final _name = TextEditingController();
  final _selected = <String>{};
  List<ImportMapping>? _mappings;
  Object? _loadError;
  bool _busy = false;
  String? _error;
  String? _saved;
  List<String> _warnings = const [];

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    try {
      final list = await ref.read(apiProvider).imports.listImportMappings();
      if (!mounted) return;
      setState(() => _mappings = list);
    } catch (e) {
      if (!mounted) return;
      setState(() => _loadError = e);
    }
  }

  Future<void> _export() async {
    final l = context.l10n;
    if (_selected.length > maxProfileMappings) {
      setState(() => _error = l.impProfTooMany(maxProfileMappings));
      return;
    }
    final name = _name.text.trim();
    final filename = profileFilename(name);
    final messenger = ScaffoldMessenger.of(context);
    final navigator = Navigator.of(context);
    setState(() {
      _busy = true;
      _error = null;
      _saved = null;
      _warnings = const [];
    });
    try {
      final bytes = await exportImportProfile(
        ref.read(dioProvider),
        _selected.toList(),
        name: name.isEmpty ? null : name,
      );
      final saved = await ref.read(csvSaverProvider)(filename, bytes);
      if (!mounted) return;
      final warnings = profileWarnings(bytes);
      if (!saved) {
        setState(() => _busy = false);
      } else if (warnings.isEmpty) {
        // The saver may pick another name when the file exists, so none is named here.
        messenger.showSnackBar(SnackBar(content: Text(l.impProfSaved)));
        navigator.pop();
      } else {
        setState(() {
          _busy = false;
          _saved = l.impProfSaved;
          _warnings = warnings;
        });
      }
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = errorMessage(e);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final scheme = Theme.of(context).colorScheme;
    final mappings = _mappings;
    return AlertDialog(
      title: Text(l.impProfExportTitle),
      content: SizedBox(
        width: 520,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.impProfExportHelp),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('imp-profile-name'),
                controller: _name,
                maxLength: 100,
                decoration: InputDecoration(labelText: l.impProfName),
              ),
              if (_loadError != null)
                Text(
                  errorMessage(_loadError!),
                  style: TextStyle(color: scheme.error),
                )
              else if (mappings == null)
                const LinearProgressIndicator()
              else if (mappings.isEmpty)
                Text(l.impProfNoMappings)
              else ...[
                Text(
                  l.impProfChoose,
                  style: Theme.of(context).textTheme.labelLarge,
                ),
                for (final m in orderedMappings(l, mappings))
                  CheckboxListTile(
                    key: ValueKey('imp-profile-pick-${m.entity}-${m.name}'),
                    dense: true,
                    contentPadding: EdgeInsets.zero,
                    controlAffinity: ListTileControlAffinity.leading,
                    title: Text('${entityLabel(l, m.entity)} · ${m.name}'),
                    value: _selected.contains(m.id),
                    onChanged: _busy
                        ? null
                        : (on) => setState(
                            () => on == true
                                ? _selected.add(m.id)
                                : _selected.remove(m.id),
                          ),
                  ),
              ],
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    key: const ValueKey('imp-profile-export-error'),
                    style: TextStyle(color: scheme.error),
                  ),
                ),
              if (_saved != null) ...[
                const SizedBox(height: 8),
                Text(_saved!),
                Text(l.impProfWarnings),
                for (final w in _warnings) Text('• $w'),
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.close),
        ),
        FilledButton(
          key: const ValueKey('imp-profile-export'),
          onPressed: _busy || _selected.isEmpty ? null : _export,
          child: Text(l.impProfExportAction),
        ),
      ],
    );
  }
}

/// Chooses a profile file, shows what importing it would do (a check that stores nothing), asks
/// what to do with stored mappings that differ, and imports it.
class ImportProfileDialog extends ConsumerStatefulWidget {
  const ImportProfileDialog({super.key});

  @override
  ConsumerState<ImportProfileDialog> createState() =>
      _ImportProfileDialogState();
}

class _ImportProfileDialogState extends ConsumerState<ImportProfileDialog> {
  String? _file;
  Object? _profile;
  OnExistingMapping _choice = OnExistingMapping.skip;
  ProfileImportReport? _report;
  String? _error;
  bool _busy = false;
  int _seq = 0;

  Future<void> _choose() async {
    final l = context.l10n;
    final PickedFile? chosen;
    try {
      chosen = await ref.read(jsonPickerProvider)();
    } catch (e) {
      // The file could not be read: the earlier preview no longer stands for the choice.
      if (!mounted) return;
      setState(() {
        _seq++;
        _file = null;
        _profile = null;
        _report = null;
        _busy = false;
        _error = errorMessage(e);
      });
      return;
    }
    final picked = chosen;
    if (picked == null || !mounted) return;
    final doc = decodeProfile(picked.bytes);
    if (doc is! Map) {
      setState(() {
        _file = null;
        _profile = null;
        _report = null;
        _error =
            '${picked.name}: ${doc == null ? l.impProfNotJson : l.impProfNotObject}';
      });
      return;
    }
    setState(() {
      _file = picked.name;
      _profile = doc;
      _report = null;
    });
    await _run(dryRun: true);
  }

  /// A check stores nothing; an import does, and then the saved mappings are read again.
  Future<void> _run({required bool dryRun}) async {
    final profile = _profile;
    if (profile == null) return;
    final seq = ++_seq;
    // Read now: the wizard outlives the dialog, which may be closed before the answer.
    final api = ref.read(apiProvider);
    final wizard = ref.read(importWizardProvider.notifier);
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final report = await api.imports.importImportProfile(
            body: ProfileImportRequest(
              profile: profile,
              dryRun: dryRun,
              onExistingMapping: _choice,
            ),
          );
      // The saved mappings and the additional fields the profile may have created. The wizard
      // shows its own load errors; one here must not hide the report.
      if (report.applied) {
        Future.wait([
          wizard.refreshSaved(),
          wizard.loadCustomFields(),
        ]).ignore();
      }
      if (!mounted || seq != _seq) return;
      setState(() {
        _busy = false;
        _report = report;
      });
    } catch (e) {
      if (!mounted || seq != _seq) return;
      setState(() {
        _busy = false;
        _report = null;
        _error = errorMessage(e);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final scheme = Theme.of(context).colorScheme;
    final r = _report;
    Widget row(String item, String result, String note, bool problem) =>
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                '$item: $result',
                style: problem ? TextStyle(color: scheme.error) : null,
              ),
              if (note.isNotEmpty)
                Text(note, style: Theme.of(context).textTheme.bodySmall),
            ],
          ),
        );
    return AlertDialog(
      title: Text(l.impProfImportTitle),
      content: SizedBox(
        width: 560,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.impProfImportHelp),
              const SizedBox(height: 12),
              OutlinedButton(
                key: const ValueKey('imp-profile-choose'),
                onPressed: _busy ? null : _choose,
                child: Text(l.impProfChooseFile),
              ),
              if (_busy) const LinearProgressIndicator(),
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    key: const ValueKey('imp-profile-error'),
                    style: TextStyle(color: scheme.error),
                  ),
                ),
              if (r != null) ...[
                const SizedBox(height: 12),
                Text(r.name, style: Theme.of(context).textTheme.titleMedium),
                if (_file != null)
                  Text(_file!, style: Theme.of(context).textTheme.bodySmall),
                const SizedBox(height: 8),
                Text(
                  profileVerdict(l, r),
                  key: const ValueKey('imp-profile-verdict'),
                ),
                if (profileHasExistingChoice(r) && !r.applied)
                  Padding(
                    padding: const EdgeInsets.only(top: 8),
                    child: DropdownButtonFormField<OnExistingMapping>(
                      key: const ValueKey('imp-profile-existing'),
                      isExpanded: true,
                      initialValue: _choice,
                      decoration: InputDecoration(labelText: l.impProfExisting),
                      items: [
                        DropdownMenuItem(
                          value: OnExistingMapping.skip,
                          child: Text(l.impProfExistingSkip),
                        ),
                        DropdownMenuItem(
                          value: OnExistingMapping.replace,
                          child: Text(l.impProfExistingReplace),
                        ),
                      ],
                      onChanged: _busy
                          ? null
                          : (v) {
                              if (v == null || v == _choice) return;
                              setState(() => _choice = v);
                              _run(dryRun: true);
                            },
                    ),
                  ),
                if (r.customFields.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  Text(
                    l.impProfFields,
                    style: Theme.of(context).textTheme.labelLarge,
                  ),
                  for (final f in r.customFields)
                    row(
                      '${f.entity.json} · ${f.key}',
                      _fieldAction(l, f.action),
                      f.detail ?? '',
                      f.action == ProfileFieldAction.conflict,
                    ),
                ],
                if (r.mappings.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  Text(
                    l.impProfMappings,
                    style: Theme.of(context).textTheme.labelLarge,
                  ),
                  for (final m in r.mappings)
                    row(
                      '${entityLabel(l, m.entity)} · ${m.name}',
                      _mappingAction(l, m.action),
                      m.problems.join(' '),
                      m.action == ProfileMappingAction.conflict,
                    ),
                ],
                if (r.warnings.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  Text(
                    l.impProfWarnings,
                    style: Theme.of(context).textTheme.labelLarge,
                  ),
                  for (final w in r.warnings) Text('• $w'),
                ],
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.close),
        ),
        if (r != null && !r.applied)
          FilledButton(
            key: const ValueKey('imp-profile-apply'),
            onPressed: _busy || r.conflicts > 0
                ? null
                : () => _run(dryRun: false),
            child: Text(l.impProfApply),
          ),
      ],
    );
  }
}

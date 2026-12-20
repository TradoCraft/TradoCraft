import 'dart:async';

import 'package:flutter/foundation.dart' show mapEquals;
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/csv_transfer.dart';
import 'imports_api.dart';
import 'mapping_logic.dart';
import 'error_actions.dart';
import 'transform_logic.dart';

/// The chosen file has no bytes.
class EmptyFileError implements Exception {
  const EmptyFileError();
}

/// The file picker failed.
class FileReadError implements Exception {
  const FileReadError();
}

/// Sentinel for [WizardState.copyWith]: keep the current value of a nullable field.
const _keep = Object();

/// One run (the check or the import): the job as last seen, whether the request is under way
/// and what it was run for.
class RunState {
  const RunState({
    this.job,
    this.starting = false,
    this.error,
    this.signature,
    this.targets,
  });
  final ImportJob? job;
  final bool starting;
  final Object? error;

  /// What the run was started for, see [runSignature].
  final String? signature;

  /// What the run's errors are about, see [WizardState.targets].
  final String? targets;

  RunState copyWith({
    Object? job = _keep,
    bool? starting,
    Object? error = _keep,
    Object? signature = _keep,
  }) => RunState(
    job: identical(job, _keep) ? this.job : job as ImportJob?,
    starting: starting ?? this.starting,
    error: identical(error, _keep) ? this.error : error,
    signature: identical(signature, _keep)
        ? this.signature
        : signature as String?,
    targets: targets,
  );
}

/// Everything the import screen shows, in the order of its steps.
class WizardState {
  const WizardState({
    this.file,
    this.uploading = false,
    this.uploadError,
    this.entity,
    this.sheet,
    this.preview,
    this.previewLoading = false,
    this.previewError,
    this.saved = const [],
    this.savedLoading = false,
    this.savedError,
    this.custom = const [],
    this.customError,
    this.customLoaded = false,
    this.customKeys = const {},
    this.droppedCustom = const [],
    this.fields = const [],
    this.changes = const [],
    this.fixed = const {},
    this.filters = const [],
    this.onDuplicate = OnDuplicate.error,
    this.matchOn = matchOnKey,
    this.proposedFrom,
    this.dry = const RunState(),
    this.apply = const RunState(),
  });

  final ImportFile? file;
  final bool uploading;
  final Object? uploadError;
  final ImportDescription? entity;
  final String? sheet;
  final ImportPreview? preview;
  final bool previewLoading;
  final Object? previewError;

  /// Saved mappings of the chosen entity.
  final List<ImportMapping> saved;
  final bool savedLoading;
  final Object? savedError;

  /// The active additional fields (ADR 0118) of the chosen entity, when it has some: what
  /// `cf_<key>` fields the mapping offers.
  final List<CustomFieldDefinition> custom;

  /// Why [custom] could not be loaded.
  final Object? customError;

  /// The definitions of the entity were loaded (the entity has some, or none to load).
  final bool customLoaded;

  /// The keys of every definition of the entity, inactive ones included: a new definition needs
  /// another key.
  final Set<String> customKeys;

  /// The additional fields are known: loaded, or the entity has none. Until then a mapping
  /// cannot be judged, and none may be checked or run (a run would silently omit the columns).
  bool get customReady => entity?.customFields == null || customLoaded;

  /// Additional fields a saved mapping named that no longer exist or are inactive; they were set
  /// to Ignore and the person is told.
  final List<String> droppedCustom;

  /// The field chosen for each file column (null = ignore), in header order.
  final List<String?> fields;

  /// What each file column does to its cells (ADR 0119), parallel to [fields]; null = nothing.
  /// May be shorter than [fields]: a missing entry is nothing.
  final List<ColumnChange?> changes;

  /// The change of file column [i], if any.
  ColumnChange? changeAt(int i) => i < changes.length ? changes[i] : null;

  /// Fields that get a fixed value in every row instead of a file column: field -> value.
  final Map<String, String> fixed;

  /// Conditions on file columns: a row for which any holds is skipped.
  final List<RowFilter> filters;

  /// What a run does with rows that have the same key.
  final OnDuplicate onDuplicate;

  /// How rows find their record as chosen ([matchOnKey] or [matchOnExternalId], ADR 0103); see
  /// [effectiveMatchOn] for what is sent.
  final String matchOn;

  /// The chosen way to match rows, as far as the mapping allows it.
  String get sentMatchOn => effectiveMatchOn(matchOn, fields, fixed: fixed);

  /// Name of the saved mapping the columns were taken from; null when paired by name.
  final String? proposedFrom;
  final RunState dry;
  final RunState apply;

  List<String> get header => preview?.columns ?? const [];

  /// The columns step can be shown: a file, an entity and a header.
  bool get mappable =>
      file != null &&
      entity != null &&
      preview != null &&
      fields.length == preview!.columns.length;

  MappingCheck? get check => mappable
      ? checkMapping(
          fields,
          entity!,
          fixed: fixed,
          custom: custom,
          customKnown: customReady,
          matchOn: sentMatchOn,
        )
      : null;

  /// Conditions on a column the header does not have (kept from another sheet): a run would be
  /// refused, so they block the check until they are removed.
  List<RowFilter> get staleFilters {
    final present = {for (final h in header) normalizeName(h)};
    return [
      for (final f in filters)
        if (!present.contains(normalizeName(f.column))) f,
    ];
  }

  bool get mappingOk =>
      mappable && customReady && !check!.blocked && staleFilters.isEmpty;

  List<ColumnPair>? get columns => mappable
      ? columnsToSend(header, fields, fixed: fixed, changes: changes)
      : null;

  /// What a run started now would be for.
  String? get signature => mappable
      ? runSignature(
          fileId: file!.id,
          entity: entity!.key,
          sheet: sheet,
          columns: columns,
          filters: filters,
          onDuplicate: onDuplicate,
          matchOn: sentMatchOn,
        )
      : null;

  /// The file and the field each of its columns feeds: what the buttons on a check's errors
  /// act on. Rules added since the check leave it as it is.
  String get targets => '${[file?.id, entity?.key, sheet, fields]}';

  /// The last check was run for the columns mapped as they are now.
  bool get errorsApply => dry.targets == targets;

  /// The check ended `done` without errors for exactly what is chosen now.
  bool get checkedClean =>
      mappingOk &&
      dry.job?.status == 'done' &&
      dry.job!.errorCount == 0 &&
      dry.signature == signature;

  /// A check exists but was run for other settings.
  bool get checkOutdated => dry.job != null && dry.signature != signature;

  WizardState copyWith({
    Object? file = _keep,
    bool? uploading,
    Object? uploadError = _keep,
    Object? entity = _keep,
    Object? sheet = _keep,
    Object? preview = _keep,
    bool? previewLoading,
    Object? previewError = _keep,
    List<ImportMapping>? saved,
    bool? savedLoading,
    Object? savedError = _keep,
    List<CustomFieldDefinition>? custom,
    Object? customError = _keep,
    bool? customLoaded,
    Set<String>? customKeys,
    List<String>? droppedCustom,
    List<String?>? fields,
    List<ColumnChange?>? changes,
    Map<String, String>? fixed,
    List<RowFilter>? filters,
    OnDuplicate? onDuplicate,
    String? matchOn,
    Object? proposedFrom = _keep,
    RunState? dry,
    RunState? apply,
  }) => WizardState(
    file: identical(file, _keep) ? this.file : file as ImportFile?,
    uploading: uploading ?? this.uploading,
    uploadError: identical(uploadError, _keep) ? this.uploadError : uploadError,
    entity: identical(entity, _keep)
        ? this.entity
        : entity as ImportDescription?,
    sheet: identical(sheet, _keep) ? this.sheet : sheet as String?,
    preview: identical(preview, _keep)
        ? this.preview
        : preview as ImportPreview?,
    previewLoading: previewLoading ?? this.previewLoading,
    previewError: identical(previewError, _keep)
        ? this.previewError
        : previewError,
    saved: saved ?? this.saved,
    savedLoading: savedLoading ?? this.savedLoading,
    savedError: identical(savedError, _keep) ? this.savedError : savedError,
    custom: custom ?? this.custom,
    customError: identical(customError, _keep) ? this.customError : customError,
    customLoaded: customLoaded ?? this.customLoaded,
    customKeys: customKeys ?? this.customKeys,
    droppedCustom: droppedCustom ?? this.droppedCustom,
    fields: fields ?? this.fields,
    changes: changes ?? this.changes,
    fixed: fixed ?? this.fixed,
    filters: filters ?? this.filters,
    onDuplicate: onDuplicate ?? this.onDuplicate,
    matchOn: matchOn ?? this.matchOn,
    proposedFrom: identical(proposedFrom, _keep)
        ? this.proposedFrom
        : proposedFrom as String?,
    dry: dry ?? this.dry,
    apply: apply ?? this.apply,
  );
}

/// The message for a failed upload or an unreadable file.
String uploadErrorText(AppLocalizations l, Object e) {
  if (e is EmptyFileError) return l.csvEmptyFile;
  if (e is FileReadError) return l.csvReadFailed;
  if (errorStatus(e) == 413) return l.impFileTooLarge;
  return errorMessage(e);
}

/// How often a queued or running job is asked for its progress.
const importPollInterval = Duration(seconds: 2);

final importWizardProvider =
    NotifierProvider.autoDispose<ImportWizard, WizardState>(ImportWizard.new);

/// The state and the requests of the import screen. Leaving the screen disposes it, which also
/// stops the polling of a background job (the job goes on, and shows in the history).
class ImportWizard extends Notifier<WizardState> {
  // One poll timer and one generation per run slot (`true` = the check, `false` = the import):
  // starting a check must not stop the polling of a running import. A response is accepted only
  // while its generation is the slot's current one and the slot still holds the job it asked
  // about; changing the settings or starting, cancelling or clearing a run moves the generation on.
  final Map<bool, Timer?> _timers = {true: null, false: null};
  final Map<bool, int> _generation = {true: 0, false: 0};
  // Only the newest preview request may fill the table (the sheet can change while one is open).
  int _previewSeq = 0;
  // Only the newest entity choice may propose a mapping once its saved mappings are loaded.
  int _entitySeq = 0;
  // The fields of the last proposal: other fields in the state were edited by the person.
  List<String?>? _proposedFields;
  // The value changes of the last proposal, by their text (see [ColumnChange.key]).
  List<String?> _proposedChanges = const [];
  // The fixed values of the last proposal: other fixed values were entered by the person.
  Map<String, String> _proposedFixed = const {};
  // The conditions and duplicate rule of the last proposal: others were chosen by the person.
  List<RowFilter> _proposedFilters = const [];
  OnDuplicate _proposedOnDuplicate = OnDuplicate.error;
  // The way to match rows of the last proposal: another one was chosen by the person.
  String _proposedMatchOn = matchOnKey;
  // The saved mapping the columns were last taken from (proposed or chosen); null when they were
  // paired by name. A column such a mapping leaves out stays out: it is never paired by name.
  ImportMapping? _mappingSource;

  ImportsClient get _api => ref.read(apiProvider).imports;

  @override
  WizardState build() {
    ref.onDispose(() {
      for (final t in _timers.values) {
        t?.cancel();
      }
    });
    return const WizardState();
  }

  /// Stops the polling of one slot and drops every response still on its way for it; returns the
  /// slot's new generation.
  int _restart(bool dryRun) {
    _timers[dryRun]?.cancel();
    _timers[dryRun] = null;
    return _generation[dryRun] = _generation[dryRun]! + 1;
  }

  void _restartAll() {
    _restart(true);
    _restart(false);
  }

  /// A response for [id] asked for in generation [gen] still belongs to the slot.
  bool _owns(bool dryRun, int gen, String? id) =>
      ref.mounted &&
      gen == _generation[dryRun] &&
      id != null &&
      (dryRun ? state.dry : state.apply).job?.id == id;

  RunState _slot(bool dryRun) => dryRun ? state.dry : state.apply;

  void _put(bool dryRun, RunState r) =>
      state = dryRun ? state.copyWith(dry: r) : state.copyWith(apply: r);

  /// Back to the first step; the chosen entity and its saved mappings stay.
  void reset() {
    _restartAll();
    _previewSeq++;
    _entitySeq++;
    _proposedFields = null;
    _proposedFixed = const {};
    _mappingSource = null;
    _resetProposedRules();
    state = WizardState(
      entity: state.entity,
      saved: state.saved,
      custom: state.custom,
      customError: state.customError,
      customLoaded: state.customLoaded,
      customKeys: state.customKeys,
    );
  }

  void _resetProposedRules() {
    _proposedFilters = const [];
    _proposedOnDuplicate = OnDuplicate.error;
    _proposedMatchOn = matchOnKey;
  }

  void fail(Object error) => state = state.copyWith(uploadError: error);

  Future<void> upload(PickedFile picked) async {
    if (picked.bytes.isEmpty) {
      fail(const EmptyFileError());
      return;
    }
    _restartAll();
    _previewSeq++;
    _proposedFields = null;
    _proposedFixed = const {};
    _mappingSource = null;
    _resetProposedRules();
    state = WizardState(
      entity: state.entity,
      saved: state.saved,
      custom: state.custom,
      customError: state.customError,
      customLoaded: state.customLoaded,
      customKeys: state.customKeys,
      uploading: true,
    );
    try {
      final file = await uploadImportFile(
        ref.read(dioProvider),
        picked.name,
        picked.bytes,
      );
      if (!ref.mounted) return;
      state = state.copyWith(
        file: file,
        uploading: false,
        sheet: file.sheets.isEmpty ? null : file.sheets.first,
      );
      await _loadPreview();
    } catch (e) {
      if (ref.mounted) state = state.copyWith(uploading: false, uploadError: e);
    }
  }

  String? _preferredEntity;

  /// The entity to choose once the entities are known and none is chosen yet.
  void preferEntity(String key) => _preferredEntity = key;

  /// Chooses the preferred entity when it is among [list] and nothing is chosen yet; once.
  void applyPreferredEntity(List<ImportDescription> list) {
    final key = _preferredEntity;
    if (key == null || state.entity != null) return;
    final e = list.where((d) => d.key == key).firstOrNull;
    if (e == null) return;
    _preferredEntity = null;
    selectEntity(e);
  }

  Future<void> selectEntity(ImportDescription e) async {
    if (state.entity?.key == e.key) return;
    final seq = ++_entitySeq;
    _restartAll();
    _proposedFields = null;
    _proposedFixed = const {};
    _mappingSource = null;
    _resetProposedRules();
    state = state.copyWith(
      entity: e,
      saved: const [],
      savedError: null,
      custom: const [],
      customError: null,
      customLoaded: false,
      customKeys: const {},
      droppedCustom: const [],
      fields: const [],
      changes: const [],
      fixed: const {},
      filters: const [],
      onDuplicate: OnDuplicate.error,
      matchOn: matchOnKey,
      proposedFrom: null,
      dry: const RunState(),
      apply: const RunState(),
    );
    await Future.wait([refreshSaved(), loadCustomFields()]);
    // Another entity was chosen, or the screen left, while the mappings loaded; or the person
    // already changed the columns: the proposal would overwrite that (only the additional
    // fields are paired then).
    if (!ref.mounted || seq != _entitySeq) return;
    if (_edited) {
      _proposeAfterCustom();
    } else {
      _propose();
    }
  }

  Future<void> selectSheet(String sheet) async {
    if (state.sheet == sheet) return;
    _restartAll();
    state = state.copyWith(
      sheet: sheet,
      dry: const RunState(),
      apply: const RunState(),
    );
    await _loadPreview();
  }

  Future<void> reloadPreview() => _loadPreview();

  Future<void> _loadPreview() async {
    final file = state.file;
    if (file == null) return;
    final seq = ++_previewSeq;
    state = state.copyWith(
      preview: null,
      previewLoading: true,
      previewError: null,
      fields: const [],
      changes: const [],
    );
    try {
      final p = await _api.previewImportFile(id: file.id, sheet: state.sheet);
      // The first proposal and the mapping controls wait for the definitions, so the additional
      // fields can be paired; a failed load does not block (it is shown, and a run is refused).
      // Another entity chosen meanwhile replaces the load: the wait moves on to the new one at
      // once instead of waiting for the old one to settle.
      Future<void>? waited;
      while (_customLoad != null && waited != _customLoad) {
        waited = _customLoad;
        await Future.any([waited!, _customReplaced.future]);
      }
      if (!ref.mounted || seq != _previewSeq) return;
      state = state.copyWith(preview: p, previewLoading: false);
      _propose();
    } catch (e) {
      if (!ref.mounted || seq != _previewSeq) return;
      state = state.copyWith(previewLoading: false, previewError: e);
    }
  }

  /// Loads the active additional fields of the chosen entity when it has some (its description
  /// names the entity there); the mapping offers `cf_<key>` for each. A preview waiting for the
  /// definitions waits for this load from now on.
  Future<void> loadCustomFields() {
    final replaced = _customReplaced;
    _customReplaced = Completer<void>();
    final load = _customLoad = _loadCustomFields();
    replaced.complete();
    return load;
  }

  Future<void> _loadCustomFields() async {
    final e = state.entity;
    final name = e?.customFields;
    if (e == null || name == null) return;
    final entity = CustomFieldEntity.fromJson(name);
    state = state.copyWith(customError: null, customLoaded: false);
    try {
      final list = await ref
          .read(apiProvider)
          .customFields
          .listDefinitions(entity: entity);
      if (!ref.mounted || state.entity?.key != e.key) return;
      state = state.copyWith(
        customLoaded: true,
        customKeys: {for (final d in list) d.key},
        custom:
            [
              for (final d in list)
                if (d.active) d,
            ]..sort((a, b) {
              final c = a.sortOrder.compareTo(b.sortOrder);
              return c != 0 ? c : a.key.compareTo(b.key);
            }),
      );
      // A retry after a failure: pair what the person has not touched.
      if (state.fields.isNotEmpty) _proposeAfterCustom();
    } catch (err) {
      if (!ref.mounted || state.entity?.key != e.key) return;
      state = state.copyWith(custom: const [], customError: err);
    }
  }

  /// Reloads the saved mappings of the chosen entity.
  Future<void> refreshSaved() async {
    final e = state.entity;
    if (e == null) return;
    state = state.copyWith(savedLoading: true, savedError: null);
    try {
      final list = await _api.listImportMappings(entity: e.key);
      if (!ref.mounted || state.entity?.key != e.key) return;
      state = state.copyWith(saved: list, savedLoading: false);
    } catch (err) {
      if (!ref.mounted || state.entity?.key != e.key) return;
      state = state.copyWith(savedLoading: false, savedError: err);
    }
  }

  Future<void>? _customLoad;
  // Completes when [_customLoad] is replaced by a newer load.
  Completer<void> _customReplaced = Completer<void>();

  bool get _fixedEdited => !mapEquals(state.fixed, _proposedFixed);

  bool get _rulesEdited =>
      filtersKey(state.filters) != filtersKey(_proposedFilters) ||
      state.onDuplicate != _proposedOnDuplicate;

  bool get _matchOnEdited => state.matchOn != _proposedMatchOn;

  /// The person changed the columns, the fixed values, the rules for rows or the way to match
  /// rows since the last proposal.
  bool get _edited {
    if (_fixedEdited || _rulesEdited || _matchOnEdited) return true;
    final f = state.fields;
    final p = _proposedFields;
    if (f.isEmpty) return false;
    if (p == null || p.length != f.length) return true;
    for (var i = 0; i < f.length; i++) {
      if (f[i] != p[i]) return true;
      final proposed = i < _proposedChanges.length ? _proposedChanges[i] : null;
      if (state.changeAt(i)?.key != proposed) return true;
    }
    return false;
  }

  /// The definitions arrived after the person began to edit: what they changed stays, saved
  /// additional fields that turn out to be gone are ignored (and the person is told), and, when
  /// the columns were paired by name, the columns they did not touch that are named like an
  /// additional field get paired. Without edits it is the whole proposal.
  void _proposeAfterCustom() {
    if (state.preview == null) return;
    if (!_edited) {
      _propose();
      return;
    }
    final before = _proposedFields;
    final current = state.fields;
    final p = state.preview;
    final e = state.entity;
    if (before == null ||
        e == null ||
        p == null ||
        current.length != before.length ||
        current.length != p.columns.length) {
      return;
    }
    // Saved additional fields were kept while they could not be judged; those that are no active
    // definition are ignored now, as a proposal with the definitions known does.
    final known = customFieldNames(state.custom).toSet();
    bool gone(String? f) =>
        f != null && isCustomFieldName(f) && !known.contains(f);
    final dropped = <String>{};
    final changes = _changesList();
    final next = [...current];
    final proposed = [...before];
    for (var i = 0; i < next.length; i++) {
      if (gone(next[i])) {
        dropped.add(next[i]!);
        next[i] = null;
        changes[i] = null;
      }
      if (gone(proposed[i])) proposed[i] = null;
    }
    final fixed = {...state.fixed};
    for (final f in fixed.keys.where(gone).toList()) {
      dropped.add(f);
      fixed.remove(f);
    }
    _proposedFixed = {
      for (final x in _proposedFixed.entries)
        if (!gone(x.key)) x.key: x.value,
    };
    // A saved mapping's choice to leave a column out stays; only columns paired by name are
    // completed by name.
    final source = _mappingSource;
    if (source == null) {
      final named = sameNameFields(p.columns, e, custom: state.custom);
      final used = {...next.nonNulls, ...fixed.keys};
      for (var i = 0; i < next.length; i++) {
        final f = named[i];
        if (f == null || !isCustomFieldName(f)) continue;
        // An untouched, unpaired column takes the additional field unless it is already used,
        // by a column or by a fixed value.
        if (current[i] == before[i] && next[i] == null && used.add(f)) {
          next[i] = f;
          proposed[i] = f;
        }
      }
    }
    _proposedFields = proposed;
    state = state.copyWith(
      fields: next,
      changes: changes,
      fixed: fixed,
      droppedCustom: [
        ...{
          if (source != null) ...droppedCustomFields(source, state.custom),
          ...dropped,
        },
      ],
    );
  }

  /// The first proposal for the file and entity chosen.
  void _propose() {
    final e = state.entity;
    final p = state.preview;
    if (e == null || p == null) return;
    final proposal = proposeMapping(
      header: p.columns,
      entity: e,
      saved: state.saved,
      custom: state.custom,
      keepUnknownCustom: !state.customReady,
    );
    _proposedFields = proposal.fields;
    _proposedChanges = [for (final c in proposal.changes) c?.key];
    final from = proposal.from;
    _mappingSource = from;
    // Fixed values the person entered stay; only proposed ones are replaced.
    final keepFixed = _fixedEdited;
    if (!keepFixed) {
      _proposedFixed = from == null
          ? const {}
          : fixedFromMapping(
              e,
              from,
              custom: state.custom,
              keepUnknownCustom: !state.customReady,
            );
    }
    // So do conditions and a duplicate rule the person chose.
    final keepRules = _rulesEdited;
    if (!keepRules) {
      _proposedFilters = from == null
          ? const []
          : filtersFromMapping(from, p.columns);
      _proposedOnDuplicate = from == null
          ? OnDuplicate.error
          : onDuplicateFromMapping(from);
    }
    // And the way to match rows; otherwise the saved mapping's, or the key without one.
    final keepMatchOn = _matchOnEdited;
    if (!keepMatchOn) {
      _proposedMatchOn = from == null ? matchOnKey : matchOnOf(from);
    }
    // Conditions the person chose stay even when this header lacks their column: they are shown
    // as such and block the check (see [WizardState.staleFilters]) until removed.
    state = state.copyWith(
      fields: proposal.fields,
      changes: proposal.changes,
      fixed: keepFixed ? state.fixed : _proposedFixed,
      filters: keepRules ? state.filters : _proposedFilters,
      onDuplicate: keepRules ? state.onDuplicate : _proposedOnDuplicate,
      matchOn: keepMatchOn ? state.matchOn : _proposedMatchOn,
      proposedFrom: from?.name,
      // Only a loaded list can say that a saved field is gone.
      droppedCustom: from == null || !state.customReady
          ? const []
          : droppedCustomFields(from, state.custom),
    );
  }

  /// Takes the columns of a saved mapping that the file has; the others are ignored.
  void useMapping(ImportMapping m) {
    final e = state.entity;
    final p = state.preview;
    if (e == null || p == null) return;
    _mappingSource = m;
    final c = columnsFromMapping(
      p.columns,
      e,
      m,
      custom: state.custom,
      keepUnknownCustom: !state.customReady,
    );
    state = state.copyWith(
      fields: c.fields,
      changes: c.changes,
      fixed: fixedFromMapping(
        e,
        m,
        custom: state.custom,
        keepUnknownCustom: !state.customReady,
      ),
      droppedCustom: state.customReady
          ? droppedCustomFields(m, state.custom)
          : const [],
      filters: filtersFromMapping(m, p.columns),
      onDuplicate: onDuplicateFromMapping(m),
      matchOn: matchOnOf(m),
      proposedFrom: m.name,
    );
  }

  /// Adds a condition that skips the rows for which it holds.
  void addFilter(RowFilter f) {
    state = state.copyWith(filters: [...state.filters, f], proposedFrom: null);
  }

  /// Whether the condition that leaves out the row of [e] can be added: false when it is
  /// there already (or there is no room), null when [e] has no cell to skip rows by.
  bool? canLeaveRow(StoredError e) {
    final f = leaveRowFilter(e);
    if (f == null) return null;
    return state.filters.length < maxFilters && !hasFilter(state.filters, f);
  }

  void leaveRow(StoredError e) {
    if (canLeaveRow(e) == true) addFilter(leaveRowFilter(e)!);
  }

  /// The file column of [e] and its change with the refused value read as empty.
  (int, ColumnChange?)? _blanked(StoredError e) {
    final column = e.fileColumn;
    final value = e.value;
    final entity = state.entity;
    if (column == null || value == null || entity == null) return null;
    final i = state.header.indexWhere(
      (h) => h.trim().toLowerCase() == column.toLowerCase(),
    );
    if (i < 0 || i >= state.fields.length) return null;
    final field = state.fields[i];
    if (field == null || !canBlankField(entity, field)) return null;
    final change = state.changeAt(i);
    if (blanksValue(change, value)) return (i, null);
    final next = withBlankedValue(change, value);
    return next == null ? null : (i, next);
  }

  /// Whether the refused value of [e] can be read as empty: false when it is already, null
  /// when its column cannot do that.
  bool? canBlankValue(StoredError e) {
    final b = _blanked(e);
    return b == null ? null : b.$2 != null;
  }

  void blankValue(StoredError e) {
    final b = _blanked(e);
    if (b != null && b.$2 != null) setChange(b.$1, b.$2);
  }

  void removeFilter(int index) {
    state = state.copyWith(
      filters: [...state.filters]..removeAt(index),
      proposedFrom: null,
    );
  }

  OnDuplicate? get _sentRule =>
      state.onDuplicate == OnDuplicate.error ? null : state.onDuplicate;

  void setOnDuplicate(OnDuplicate rule) {
    if (rule == state.onDuplicate) return;
    state = state.copyWith(onDuplicate: rule, proposedFrom: null);
  }

  /// How rows find their record: [matchOnKey] or [matchOnExternalId].
  void setMatchOn(String matchOn) {
    state = state.copyWith(matchOn: matchOn, proposedFrom: null);
  }

  /// A definition created from file column [index] (ADR 0118): it joins the loaded definitions
  /// without reloading them (what was edited stays), and the column takes its field, with the
  /// date pattern its values are written in when they are not `YYYY-MM-DD`. Nothing happens to
  /// the columns when another entity or file is chosen meanwhile. Whether the column was paired.
  bool addCustomField(
    CustomFieldDefinition d, {
    required String entity,
    int? index,
    String? column,
    String? dateFormat,
  }) {
    if (state.entity?.key != entity) return false;
    final known = state.custom.any((c) => c.key == d.key);
    state = state.copyWith(
      customKeys: {...state.customKeys, d.key},
      custom: known || !d.active ? state.custom : [...state.custom, d],
    );
    if (index == null ||
        index < 0 ||
        index >= state.fields.length ||
        index >= state.header.length ||
        state.header[index] != column ||
        state.fields[index] != null) {
      return false;
    }
    setField(index, customFieldName(d.key));
    if (dateFormat != null) setChange(index, ColumnChange.date(dateFormat));
    return true;
  }

  /// A definition created here was deleted again: it leaves the fields of the entity, and the
  /// columns that had it are ignored.
  void removeCustomField(CustomFieldDefinition d, {required String entity}) {
    if (state.entity?.key != entity) return;
    final name = customFieldName(d.key);
    for (var i = 0; i < state.fields.length; i++) {
      if (state.fields[i] == name) setField(i, null);
    }
    state = state.copyWith(
      customKeys: {...state.customKeys}..remove(d.key),
      custom: [
        for (final c in state.custom)
          if (c.key != d.key) c,
      ],
    );
  }

  /// Gives file column [index] the field [field] (null = ignore). A value change stays with the
  /// column when its field changes, and is dropped when the column is ignored.
  void setField(int index, String? field) {
    final f = [...state.fields];
    f[index] = field;
    final changes = _changesList();
    if (field == null) changes[index] = null;
    state = state.copyWith(fields: f, changes: changes, proposedFrom: null);
  }

  /// The changes padded to one per file column, to be edited.
  List<ColumnChange?> _changesList() => [
    for (var i = 0; i < state.fields.length; i++) state.changeAt(i),
  ];

  /// Sets what file column [index] does to its cells (null = nothing). A check run before is
  /// out of date then: the run signature covers the change.
  void setChange(int index, ColumnChange? change) {
    if (index < 0 || index >= state.fields.length) return;
    if (state.fields[index] == null) return;
    final changes = _changesList();
    if (changes[index] == change) return;
    changes[index] = change;
    state = state.copyWith(changes: changes, proposedFrom: null);
  }

  /// Gives [field] the fixed [value] in every row (replacing an earlier one).
  void setFixed(String field, String value) {
    state = state.copyWith(
      fixed: {...state.fixed, field: value},
      proposedFrom: null,
    );
  }

  void removeFixed(String field) {
    state = state.copyWith(
      fixed: {...state.fixed}..remove(field),
      proposedFrom: null,
    );
  }

  /// Saves the current pairs under [name] (an existing mapping with that name is replaced).
  Future<void> saveMapping(String name) async {
    final e = state.entity!;
    final pairs = [
      for (var i = 0; i < state.header.length; i++)
        if (state.fields[i] != null)
          state.changeAt(i)?.pair(state.header[i], state.fields[i]!) ??
              ColumnPair(column: state.header[i], field: state.fields[i]!),
      for (final e in state.fixed.entries)
        ColumnPair(value: e.value, field: e.key),
    ];
    await _api.saveImportMapping(
      body: MappingInput(
        supportsTransforms: true,
        columns: pairs,
        entity: e.key,
        name: name,
        // Sent even when they are the defaults: the server keeps the stored settings of a
        // mapping when they are absent, and these replace them.
        filters: state.filters,
        onDuplicate: state.onDuplicate,
        matchOn: state.sentMatchOn == matchOnExternalId
            ? MatchOn.externalId
            : MatchOn.key,
      ),
    );
    if (ref.mounted) await refreshSaved();
  }

  Future<void> deleteMapping(ImportMapping m) async {
    await _api.deleteImportMapping(id: m.id);
    if (ref.mounted) await refreshSaved();
  }

  /// Runs the file through the importer: a check ([dryRun]) or the real import. A finished job
  /// comes back at once; a queued one is polled until it ends.
  Future<void> run({required bool dryRun}) async {
    final sig = state.signature;
    final targets = state.targets;
    final file = state.file;
    final e = state.entity;
    if (sig == null || file == null || e == null || !state.mappingOk) return;
    final gen = _restart(dryRun);
    _put(dryRun, const RunState(starting: true));
    try {
      final job = await _api.createImportJob(
        body: CreateJob(
          fileId: file.id,
          entity: e.key,
          sheet: state.sheet,
          columns: state.columns,
          dryRun: dryRun,
          filters: state.filters.isEmpty ? null : state.filters,
          onDuplicate: _sentRule,
          matchOn: matchOnValue(state.sentMatchOn),
        ),
      );
      // The settings changed or another run was started meanwhile: this job is not the slot's.
      if (!ref.mounted || gen != _generation[dryRun]) return;
      _put(dryRun, RunState(job: job, signature: sig, targets: targets));
      if (jobIsActive(job)) _schedulePoll(dryRun, job.id);
    } catch (err) {
      if (!ref.mounted || gen != _generation[dryRun]) return;
      _put(dryRun, _slot(dryRun).copyWith(starting: false, error: err));
    }
  }

  void _schedulePoll(bool dryRun, String id) {
    _timers[dryRun]?.cancel();
    final gen = _generation[dryRun]!;
    _timers[dryRun] = Timer(importPollInterval, () => _poll(dryRun, id, gen));
  }

  Future<void> _poll(bool dryRun, String id, int gen) async {
    if (!_owns(dryRun, gen, id)) return;
    try {
      final job = await _api.getImportJob(id: id);
      if (!_owns(dryRun, gen, id)) return;
      _put(dryRun, _slot(dryRun).copyWith(job: job, error: null));
      if (jobIsActive(job)) _schedulePoll(dryRun, id);
    } catch (err) {
      if (!_owns(dryRun, gen, id)) return;
      // A failed poll (a network blip) is shown and tried again; the job itself goes on.
      _put(dryRun, _slot(dryRun).copyWith(error: err));
      _schedulePoll(dryRun, id);
    }
  }

  /// Cancels the job of a run that is still queued.
  Future<void> cancel({required bool dryRun}) async {
    final id = _slot(dryRun).job?.id;
    if (id == null) return;
    // A poll still on its way would bring back the job as it was before the cancellation.
    final gen = _restart(dryRun);
    try {
      final job = await _api.cancelImportJob(id: id);
      if (!_owns(dryRun, gen, id)) return;
      _put(dryRun, _slot(dryRun).copyWith(job: job, error: null));
    } catch (err) {
      if (!_owns(dryRun, gen, id)) return;
      // 409: the worker picked it up in the meantime. Show why and look at the job again.
      _put(dryRun, _slot(dryRun).copyWith(error: err));
      _schedulePoll(dryRun, id);
    }
  }
}

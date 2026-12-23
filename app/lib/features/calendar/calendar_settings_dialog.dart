import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import 'calendar_feed_section.dart';
import 'calendar_google_section.dart';
import 'calendar_microsoft_section.dart';
import 'calendar_resources_section.dart';
import 'calendar_repository.dart';
import 'calendar_zone.dart';
import 'zone_picker.dart';

/// Reminder choices in minutes before a meeting; null is "no reminder".
const reminderChoices = <int?>[null, 0, 5, 10, 15, 30, 60, 120, 1440];

/// The personal calendar settings (time zone, reminder, mail, invitations as calendar files, the
/// Microsoft 365 sync, the feed link), and for administrators the company's time zone and its
/// Microsoft 365 connection.
Future<void> showCalendarSettings(BuildContext context) {
  return showDialog<void>(
    context: context,
    builder: (_) => const CalendarSettingsDialog(),
  );
}

class CalendarSettingsDialog extends ConsumerStatefulWidget {
  const CalendarSettingsDialog({super.key});

  @override
  ConsumerState<CalendarSettingsDialog> createState() => _SettingsState();
}

class _SettingsState extends ConsumerState<CalendarSettingsDialog> {
  CalendarSettings? _s;
  final _zone = TextEditingController();
  final _company = TextEditingController();
  int? _reminder;
  bool _mail = true;
  bool _activities = true;
  bool _invites = false;
  bool _microsoft = false;
  // The switch was changed in the dialog: a later look at the connection keeps that choice.
  bool _microsoftTouched = false;
  // Whether the switch is on offer is being asked again: saving waits for the answer.
  bool _checking = false;
  // Counts those questions: only the answer to the last one is taken over.
  int _checkRound = 0;
  // Whether the company's connection is in force, so the switch is on offer.
  bool _available = false;
  // The same for Google (ADR 0130). A person syncs with one of the two.
  bool _google = false;
  bool _googleTouched = false;
  bool _googleAvailable = false;
  bool _saving = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    ref
        .read(calendarRepositoryProvider)
        .settings()
        .then((s) {
          if (!mounted) return;
          setState(() {
            _s = s;
            _zone.text = s.timeZone ?? '';
            _company.text = s.companyTimeZone;
            _reminder = s.reminderMinutes;
            _mail = s.emailNotifications;
            _activities = s.activityReminders;
            _invites = s.inviteMails;
            _microsoft = s.microsoftSync;
            _available = s.microsoftAvailable;
            _google = s.googleSync;
            _googleAvailable = s.googleAvailable;
          });
        })
        .catchError((Object e) {
          if (mounted) setState(() => _error = errorMessage(e));
        });
  }

  /// After the administrator changed the connection: whether the personal sync is on offer may
  /// have changed. Only that is taken over; what was edited in the dialog stays.
  Future<void> _reloadAvailability() async {
    final round = ++_checkRound;
    setState(() => _checking = true);
    try {
      final s = await ref.read(calendarRepositoryProvider).settings();
      if (!mounted || round != _checkRound) return;
      setState(() {
        _s = s;
        _available = s.microsoftAvailable;
        if (!_microsoftTouched) _microsoft = s.microsoftSync;
        _googleAvailable = s.googleAvailable;
        if (!_googleTouched) _google = s.googleSync;
      });
    } catch (e) {
      if (!mounted || round != _checkRound) return;
      setState(() {
        // Not known: the save leaves the choice as stored.
        _available = false;
        _googleAvailable = false;
        _error = errorMessage(e);
      });
    } finally {
      if (mounted && round == _checkRound) setState(() => _checking = false);
    }
  }

  @override
  void dispose() {
    _zone.dispose();
    _company.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final s = _s;
    if (s == null) return;
    final repo = ref.read(calendarRepositoryProvider);
    // Everything the save needs is read now: the dialog may be closed while it runs, and the
    // writes still finish and refresh the shown zone.
    final container = ProviderScope.containerOf(context, listen: false);
    final isAdmin =
        ref.read(meProvider).value?.permissions.contains('users.admin') ??
        false;
    final company = _company.text.trim();
    final input = CalendarSettingsInput(
      timeZone: _zone.text.trim().isEmpty ? null : _zone.text.trim(),
      reminderMinutes: _reminder,
      emailNotifications: _mail,
      activityReminders: _activities,
      inviteMails: _invites,
      // Only offered while the company is connected; otherwise the choice is kept, unless
      // the other calendar was switched on (one calendar per person).
      microsoftSync: _available
          ? _microsoft
          : (_googleAvailable && _google ? false : null),
      googleSync: _googleAvailable
          ? _google
          : (_available && _microsoft ? false : null),
    );
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      if (isAdmin && company != s.companyTimeZone && company.isNotEmpty) {
        try {
          await repo.saveCompanyTimeZone(company);
        } finally {
          // Saved or not, the screens read the zone again.
          container.invalidate(calendarZoneProvider);
        }
      }
      try {
        await repo.saveSettings(input);
      } finally {
        // The screens show times in the zone that may just have changed.
        container.invalidate(calendarZoneProvider);
      }
      if (!mounted) return;
      ScaffoldMessenger.maybeOf(
        context,
      )?.showSnackBar(SnackBar(content: Text(context.l10n.calSettingsSaved)));
      Navigator.pop(context);
    } catch (e) {
      if (mounted) {
        setState(() {
          _saving = false;
          _error = errorMessage(e);
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final s = _s;
    final isAdmin =
        ref.watch(meProvider).value?.permissions.contains('users.admin') ??
        false;
    final choices = {
      ...reminderChoices,
      if (_reminder != null) _reminder,
    }.toList();
    return AlertDialog(
      title: Text(l.calSettings),
      content: SizedBox(
        width: 420,
        child: s == null
            ? (_error != null
                  ? Text(_error!)
                  : const Center(
                      heightFactor: 2,
                      child: CircularProgressIndicator(),
                    ))
            : SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    ZoneField(
                      key: const ValueKey('settings-zone'),
                      controller: _zone,
                      label: l.calSettingsTimeZone,
                      helperText: l.calSettingsTimeZoneHint(s.companyTimeZone),
                      emptyLabel: l.calZoneCompany(s.companyTimeZone),
                      onChanged: () => setState(() {}),
                    ),
                    const SizedBox(height: Space.md),
                    DropdownButtonFormField<int?>(
                      key: const ValueKey('settings-reminder'),
                      initialValue: _reminder,
                      isExpanded: true,
                      decoration: InputDecoration(
                        labelText: l.calSettingsReminder,
                      ),
                      items: [
                        for (final m in choices)
                          DropdownMenuItem(
                            value: m,
                            child: Text(
                              m == null
                                  ? l.calReminderOff
                                  : l.calReminderMinutes(m),
                            ),
                          ),
                      ],
                      onChanged: (v) => setState(() => _reminder = v),
                    ),
                    SwitchListTile(
                      key: const ValueKey('settings-mail'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.calSettingsMail),
                      value: _mail,
                      onChanged: (v) => setState(() => _mail = v),
                    ),
                    SwitchListTile(
                      key: const ValueKey('settings-invites'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.calSettingsInvites),
                      subtitle: Text(l.calSettingsInvitesHint),
                      value: _invites,
                      onChanged: _mail
                          ? (v) => setState(() => _invites = v)
                          : null,
                    ),
                    if (_available)
                      SwitchListTile(
                        key: const ValueKey('settings-microsoft'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(l.calSettingsMicrosoft),
                        subtitle: Text(l.calSettingsMicrosoftHint),
                        value: _microsoft,
                        onChanged: (v) => setState(() {
                          _microsoft = v;
                          _microsoftTouched = true;
                          // Even when already off: a later look keeps it off.
                          if (v) {
                            _google = false;
                            _googleTouched = true;
                          }
                        }),
                      ),
                    if (_googleAvailable)
                      SwitchListTile(
                        key: const ValueKey('settings-google'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(l.calSettingsGoogle),
                        subtitle: Text(l.calSettingsGoogleHint),
                        value: _google,
                        onChanged: (v) => setState(() {
                          _google = v;
                          _googleTouched = true;
                          if (v) {
                            _microsoft = false;
                            _microsoftTouched = true;
                          }
                        }),
                      ),
                    SwitchListTile(
                      key: const ValueKey('settings-activities'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.calSettingsActivities),
                      value: _activities,
                      onChanged: (v) => setState(() => _activities = v),
                    ),
                    if (isAdmin)
                      ZoneField(
                        key: const ValueKey('settings-company-zone'),
                        controller: _company,
                        label: l.calSettingsCompanyZone,
                        onChanged: () => setState(() {}),
                      ),
                    const Divider(height: Space.lg),
                    const CalendarFeedSection(),
                    if (isAdmin) ...[
                      const Divider(height: Space.lg),
                      const CalendarResourcesSection(),
                      const Divider(height: Space.lg),
                      CalendarMicrosoftSection(onChanged: _reloadAvailability),
                      const Divider(height: Space.lg),
                      CalendarGoogleSection(onChanged: _reloadAvailability),
                    ],
                    if (_error != null)
                      Padding(
                        padding: const EdgeInsets.only(top: Space.sm),
                        child: Text(
                          _error!,
                          style: TextStyle(
                            color: Theme.of(context).colorScheme.error,
                          ),
                        ),
                      ),
                  ],
                ),
              ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('settings-save'),
          onPressed: s == null || _saving || _checking ? null : _save,
          child: Text(l.calSave),
        ),
      ],
    );
  }
}

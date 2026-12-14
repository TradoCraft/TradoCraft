import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart' as fmt;
import 'call_dialogs.dart';

/// Incoming-call screen: opened by a phone system (for example the 3CX client's "Open Contact in
/// Custom CRM") with the caller's number, as `/helpdesk/incoming-call?phoneNumber=...`.
///
/// Opening the page only looks the caller up. The agent decides what the call is about: open one
/// of the caller's tickets or start a new one. A number shared by several people (a switchboard)
/// is never resolved automatically, and an unknown or withheld number can still start a ticket.
class IncomingCallPage extends ConsumerStatefulWidget {
  const IncomingCallPage({super.key, required this.phoneNumber});

  final String phoneNumber;

  @override
  ConsumerState<IncomingCallPage> createState() => _IncomingCallPageState();
}

class _IncomingCallPageState extends ConsumerState<IncomingCallPage> {
  LookupResult? _result;
  bool _loading = true;
  String? _error;

  /// The person on the phone: the one match, or the one picked from several.
  Contact? _contact;

  /// The agent said the caller is none of the people sharing the number.
  bool _noneOfThese = false;
  List<Ticket>? _tickets;
  String? _ticketsError;

  /// Counts lookups, so a late answer for an earlier number is dropped.
  int _generation = 0;

  String get _phone => widget.phoneNumber.trim();

  @override
  void initState() {
    super.initState();
    _lookUp();
  }

  /// A 401 means the stored sign-in is no longer accepted: sign out, and the router sends the
  /// agent to sign in and back to this page.
  bool _signedOutBy(Object e) {
    if (e is DioException && e.response?.statusCode == 401) {
      ref.read(sessionProvider.notifier).signOut();
      return true;
    }
    return false;
  }

  Future<void> _lookUp() async {
    final generation = ++_generation;
    setState(() {
      _loading = true;
      _error = null;
      _result = null;
      _noneOfThese = false;
      _contact = null;
      _tickets = null;
      _ticketsError = null;
    });
    if (_phone.isEmpty) {
      setState(() => _loading = false);
      return;
    }
    try {
      final found = await ref
          .read(apiProvider)
          .crm
          .lookupContacts(phone: _phone);
      if (!mounted || generation != _generation) return;
      setState(() => _result = found);
      final active = found.contacts.where((c) => c.active).toList();
      if (active.length == 1) await _choose(active.single);
    } catch (e) {
      if (!mounted || generation != _generation || _signedOutBy(e)) return;
      // A number the server cannot read as a phone number (for example withheld) is not an
      // error: the agent can still start a ticket.
      if (e is DioException && e.response?.statusCode == 422) return;
      setState(() => _error = errorMessage(e));
    } finally {
      if (mounted && generation == _generation) {
        setState(() => _loading = false);
      }
    }
  }

  Future<void> _choose(Contact? contact) async {
    final generation = _generation;
    setState(() {
      _contact = contact;
      _tickets = null;
      _ticketsError = null;
    });
    if (contact == null) return;
    try {
      final page = await ref
          .read(apiProvider)
          .helpdesk
          .listTickets(contactId: contact.id, status: 'active', limit: 20);
      if (mounted && generation == _generation && _contact?.id == contact.id) {
        setState(() => _tickets = page.items);
      }
    } catch (e) {
      if (!mounted || _signedOutBy(e)) return;
      if (generation == _generation && _contact?.id == contact.id) {
        setState(() => _ticketsError = errorMessage(e));
      }
    }
  }

  Future<void> _startTicket({CustomerMatch? customer}) async {
    final created = await showCallDialog(
      context,
      contact: _contact,
      customer: _contact == null ? customer : null,
      phone: _phone,
    );
    if (created != null && mounted) {
      context.go('/helpdesk/${created.ticket.id}');
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final result = _result;
    final active = result?.contacts.where((c) => c.active).toList() ?? [];
    final shared = active.length > 1;
    final me = ref.watch(meProvider).asData?.value;

    return Scaffold(
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              const Icon(AppIcons.phoneCallback),
              const SizedBox(width: 8),
              Text(l.callIncoming, style: theme.textTheme.headlineSmall),
              const Spacer(),
              if (me != null) Text(l.signedInAs(me.displayName)),
              TextButton(
                // Signing out sends the router to sign-in, which returns to this page.
                onPressed: () => ref.read(sessionProvider.notifier).signOut(),
                child: Text(l.incomingCallSwitchAccount),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l.phoneNumber, style: theme.textTheme.labelMedium),
                  SelectableText(
                    _phone.isEmpty ? l.unknownCaller : _phone,
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 8),
                  if (_loading) const LinearProgressIndicator(),
                  if (_error != null) ...[
                    Text(
                      _error!,
                      style: TextStyle(color: theme.colorScheme.error),
                    ),
                    TextButton(onPressed: _lookUp, child: Text(l.retry)),
                  ],
                  if (!_loading && _error == null) ..._callerSection(l, theme),
                ],
              ),
            ),
          ),
          if (_contact != null) ...[
            const SizedBox(height: 12),
            _ticketsCard(l, theme),
          ],
          if (!_loading &&
              _error == null &&
              !(shared && _contact == null && !_noneOfThese)) ...[
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerLeft,
              child: FilledButton.icon(
                onPressed: _startTicket,
                icon: const Icon(AppIcons.add),
                label: Text(l.newTicket),
              ),
            ),
          ],
        ],
      ),
    );
  }

  /// The match: one person, a choice between several, a customer, or nobody.
  List<Widget> _callerSection(AppLocalizations l, ThemeData theme) {
    final result = _result;
    if (result == null) return [Text(l.unknownCaller)];
    final active = result.contacts.where((c) => c.active).toList();
    if (active.length > 1 && _noneOfThese) return [Text(l.unknownCaller)];
    if (active.length > 1) {
      return [
        Text(l.incomingCallShared),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final c in active)
              ChoiceChip(
                label: Text('${c.fullName} (${c.customerName})'),
                selected: _contact?.id == c.id,
                onSelected: (_) => _choose(c),
              ),
            ActionChip(
              label: Text(l.incomingCallNoneOfThese),
              // Still lets the agent start a ticket, with the person linked later.
              onPressed: () => setState(() {
                _noneOfThese = true;
                _contact = null;
                _tickets = null;
                _ticketsError = null;
              }),
            ),
          ],
        ),
      ];
    }
    if (active.length == 1) {
      final c = active.single;
      return [
        ListTile(
          contentPadding: EdgeInsets.zero,
          leading: const Icon(AppIcons.person),
          title: Text('${c.fullName} · ${c.customerName}'),
        ),
      ];
    }
    if (result.customers.isNotEmpty) {
      return [
        for (final c in result.customers)
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: const Icon(AppIcons.business),
            title: Text(c.name),
            subtitle: Text(l.customerMainNumber(c.name)),
            // The main number matched: a call logged from here belongs to this customer.
            trailing: OutlinedButton(
              key: ValueKey('incoming-customer-${c.id}'),
              onPressed: () => _startTicket(customer: c),
              child: Text(l.logCall),
            ),
          ),
      ];
    }
    return [Text(_phone.isEmpty ? l.unknownCaller : l.nobodyFound)];
  }

  Widget _ticketsCard(AppLocalizations l, ThemeData theme) {
    final tickets = _tickets;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.incomingCallOpenTickets, style: theme.textTheme.titleSmall),
            if (_ticketsError != null)
              Text(
                _ticketsError!,
                style: TextStyle(color: theme.colorScheme.error),
              )
            else if (tickets == null)
              const LinearProgressIndicator()
            else if (tickets.isEmpty)
              Text(l.incomingCallNoOpenTickets)
            else
              for (final t in tickets)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text('${t.number} · ${t.subject}'),
                  subtitle: Text(
                    l.incomingCallStatusLine(
                      l.ticketStatus(t.status),
                      fmt.date(t.updatedAt),
                    ),
                  ),
                  trailing: const Icon(AppIcons.chevronRight),
                  onTap: () => context.push('/helpdesk/${t.id}'),
                ),
          ],
        ),
      ),
    );
  }
}

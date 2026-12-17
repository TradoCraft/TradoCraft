import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/custom_fields_section.dart';
import '../../shared/live_record_watcher.dart';

/// Shows the form for a person at [customer]; returns the saved contact.
Future<Contact?> showContactForm(
  BuildContext context, {
  required Customer customer,
  Contact? contact,
}) => showDialog<Contact>(
  context: context,
  builder: (_) => ContactForm(customer: customer, contact: contact),
);

class _PhoneRow {
  _PhoneRow(this.label, String number)
    : number = TextEditingController(text: number);
  String label;
  final TextEditingController number;
}

/// A person at a customer: name, how to address them, their language (or the customer's),
/// roles, e-mail addresses, phone numbers and access to the customer portal.
class ContactForm extends ConsumerStatefulWidget {
  const ContactForm({super.key, required this.customer, this.contact});

  final Customer customer;
  final Contact? contact;

  @override
  ConsumerState<ContactForm> createState() => _ContactFormState();
}

class _ContactFormState extends ConsumerState<ContactForm> {
  final _form = GlobalKey<FormState>();
  late Contact? _contact = widget.contact;
  late final _first = TextEditingController(text: _contact?.firstName);
  late final _last = TextEditingController(text: _contact?.lastName);
  late final _job = TextEditingController(text: _contact?.jobTitle);
  late final _emails = TextEditingController(
    text: _contact?.emails.map((e) => e.email).join(', '),
  );
  late final _notes = TextEditingController(text: _contact?.notes);
  late final List<_PhoneRow> _phones = [
    for (final p in _contact?.phones ?? const <ContactPhone>[])
      _PhoneRow(p.label, p.number),
  ];
  late String _title = _contact?.title ?? 'none';
  late String _addressForm = _contact?.addressForm ?? 'formal';
  late String? _language = _contact?.language;
  late final Set<String> _roles = {...?_contact?.roles};
  late bool _active = _contact?.active ?? true;
  late bool _portal = _contact?.portalAccess ?? false;
  late String _scope = _contact?.portalScope ?? 'own';
  bool _saving = false;
  bool _conflict = false;
  String? _error;
  // Whether the additional fields hold a draft that is not saved: closing would lose it.
  final _fieldsDirty = ValueNotifier<bool>(false);

  @override
  void dispose() {
    _fieldsDirty.dispose();
    for (final t in [_first, _last, _job, _emails, _notes]) {
      t.dispose();
    }
    for (final p in _phones) {
      p.number.dispose();
    }
    super.dispose();
  }

  Future<void> _reload() async {
    final current = _contact;
    if (current == null) return;
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final fresh = await ref.read(apiProvider).crm.getContact(id: current.id);
      if (!mounted) return;
      for (final p in _phones) {
        p.number.dispose();
      }
      setState(() {
        _contact = fresh;
        _first.text = fresh.firstName;
        _last.text = fresh.lastName;
        _job.text = fresh.jobTitle;
        _emails.text = fresh.emails.map((e) => e.email).join(', ');
        _notes.text = fresh.notes;
        _phones
          ..clear()
          ..addAll([
            for (final p in fresh.phones) _PhoneRow(p.label, p.number),
          ]);
        _title = fresh.title;
        _addressForm = fresh.addressForm;
        _language = fresh.language;
        _roles
          ..clear()
          ..addAll(fresh.roles);
        _active = fresh.active;
        _portal = fresh.portalAccess;
        _scope = fresh.portalScope;
        _conflict = false;
      });
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _save() async {
    if (!_form.currentState!.validate()) return;
    // The footer Save closes the dialog; the additional fields have their own Save.
    if (!await confirmCustomFieldsLeave(context, _fieldsDirty)) return;
    if (!mounted) return;
    setState(() {
      _saving = true;
      _error = null;
    });
    final c = _contact;
    final input = ContactInput(
      firstName: _first.text.trim(),
      lastName: _last.text.trim(),
      jobTitle: _job.text.trim(),
      title: _title,
      addressForm: _addressForm,
      language: _language,
      roles: _roles.toList(),
      notes: _notes.text.trim(),
      active: _active,
      portalAccess: _portal,
      portalScope: _scope,
      emails: _emails.text
          .split(RegExp(r'[,;\s]+'))
          .where((e) => e.isNotEmpty)
          .toList(),
      phones: [
        for (final p in _phones)
          if (p.number.text.trim().isNotEmpty)
            PhoneInput(label: p.label, number: p.number.text.trim()),
      ],
      expectedVersion: c?.version,
    );
    try {
      final crm = ref.read(apiProvider).crm;
      final saved = c == null
          ? await crm.createContact(id: widget.customer.id, body: input)
          : await crm.updateContact(id: c.id, body: input);
      if (mounted) Navigator.pop(context, saved);
    } catch (e) {
      if (mounted) {
        setState(() {
          _conflict = isRecordChangedError(e);
          _error = _conflict ? null : errorMessage(e);
        });
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = _contact;
    const gap = SizedBox(width: 12, height: 12);
    return ValueListenableBuilder<bool>(
      valueListenable: _fieldsDirty,
      builder: (context, dirty, child) => PopScope(
        canPop: !dirty,
        onPopInvokedWithResult: (didPop, _) async {
          if (didPop) return;
          if (await confirmCustomFieldsLeave(context, _fieldsDirty) &&
              context.mounted) {
            Navigator.pop(context);
          }
        },
        child: child!,
      ),
      child: _dialog(context, c, gap),
    );
  }

  Widget _dialog(BuildContext context, Contact? c, Widget gap) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(c == null ? l.newContact : l.editContact),
      content: SizedBox(
        width: 640,
        child: Form(
          key: _form,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  widget.customer.name,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                gap,
                Row(
                  children: [
                    SizedBox(
                      width: 170,
                      child: DropdownButtonFormField<String>(
                        isExpanded: true,
                        initialValue: _title,
                        decoration: InputDecoration(labelText: l.personTitle),
                        items: [
                          for (final t in ['none', 'mr', 'ms'])
                            DropdownMenuItem(
                              value: t,
                              child: Text(l.personTitleLabel(t)),
                            ),
                        ],
                        onChanged: (v) => setState(() => _title = v!),
                      ),
                    ),
                    gap,
                    Expanded(
                      child: TextFormField(
                        controller: _first,
                        decoration: InputDecoration(labelText: l.firstName),
                      ),
                    ),
                    gap,
                    Expanded(
                      child: TextFormField(
                        controller: _last,
                        decoration: InputDecoration(labelText: l.lastName),
                        validator: (v) =>
                            (v ?? '').trim().isEmpty ? l.required : null,
                      ),
                    ),
                  ],
                ),
                gap,
                TextFormField(
                  controller: _job,
                  decoration: InputDecoration(labelText: l.jobTitle),
                ),
                gap,
                Row(
                  children: [
                    Expanded(
                      child: DropdownButtonFormField<String?>(
                        isExpanded: true,
                        initialValue: _language,
                        decoration: InputDecoration(labelText: l.language),
                        items: [
                          DropdownMenuItem<String?>(
                            value: null,
                            child: Text(
                              l.languageSameAsCustomer(
                                languageName(widget.customer.language),
                              ),
                            ),
                          ),
                          for (final code in languageChoices(_language))
                            DropdownMenuItem<String?>(
                              value: code,
                              child: Text(languageName(code)),
                            ),
                        ],
                        onChanged: (v) => setState(() => _language = v),
                      ),
                    ),
                    gap,
                    Expanded(
                      child: DropdownButtonFormField<String>(
                        isExpanded: true,
                        initialValue: _addressForm,
                        decoration: InputDecoration(labelText: l.addressForm),
                        items: [
                          DropdownMenuItem(
                            value: 'formal',
                            child: Text(l.addressFormal),
                          ),
                          DropdownMenuItem(
                            value: 'informal',
                            child: Text(l.addressInformal),
                          ),
                        ],
                        onChanged: (v) => setState(() => _addressForm = v!),
                      ),
                    ),
                  ],
                ),
                gap,
                Text(l.roles, style: Theme.of(context).textTheme.labelLarge),
                Wrap(
                  spacing: 8,
                  children: [
                    for (final r in contactRoles)
                      FilterChip(
                        label: Text(l.contactRole(r)),
                        selected: _roles.contains(r),
                        onSelected: (on) => setState(
                          () => on ? _roles.add(r) : _roles.remove(r),
                        ),
                      ),
                  ],
                ),
                gap,
                TextFormField(
                  controller: _emails,
                  decoration: InputDecoration(labelText: l.emailAddresses),
                ),
                gap,
                Row(
                  children: [
                    Text(
                      l.phoneNumbers,
                      style: Theme.of(context).textTheme.labelLarge,
                    ),
                    const Spacer(),
                    TextButton.icon(
                      onPressed: () =>
                          setState(() => _phones.add(_PhoneRow('work', ''))),
                      icon: const Icon(AppIcons.add),
                      label: Text(l.addPhone),
                    ),
                  ],
                ),
                for (final (i, p) in _phones.indexed)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: Row(
                      children: [
                        SizedBox(
                          width: 170,
                          child: DropdownButtonFormField<String>(
                            isExpanded: true,
                            initialValue: p.label,
                            items: [
                              for (final k in [
                                'work',
                                'mobile',
                                'direct',
                                'other',
                              ])
                                DropdownMenuItem(
                                  value: k,
                                  child: Text(l.phoneLabel(k)),
                                ),
                            ],
                            onChanged: (v) => setState(() => p.label = v!),
                          ),
                        ),
                        gap,
                        Expanded(
                          child: TextFormField(
                            controller: p.number,
                            decoration: InputDecoration(hintText: l.phoneHint),
                          ),
                        ),
                        IconButton(
                          tooltip: l.remove,
                          onPressed: () => setState(() => _phones.removeAt(i)),
                          icon: const Icon(AppIcons.close),
                        ),
                      ],
                    ),
                  ),
                gap,
                TextFormField(
                  controller: _notes,
                  minLines: 1,
                  maxLines: 4,
                  decoration: InputDecoration(labelText: l.notes),
                ),
                const Divider(height: 28),
                SwitchListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text(l.portalAccess),
                  value: _portal,
                  onChanged: (v) => setState(() => _portal = v),
                ),
                if (_portal)
                  DropdownButtonFormField<String>(
                    initialValue: _scope,
                    decoration: InputDecoration(labelText: l.portalScope),
                    items: [
                      DropdownMenuItem(
                        value: 'own',
                        child: Text(l.portalScopeOwn),
                      ),
                      DropdownMenuItem(
                        value: 'customer',
                        child: Text(l.portalScopeCustomer),
                      ),
                    ],
                    onChanged: (v) => setState(() => _scope = v!),
                  ),
                if (c != null)
                  SwitchListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(l.active),
                    subtitle: _active ? null : Text(l.inactiveContact),
                    value: _active,
                    onChanged: (v) => setState(() => _active = v),
                  ),
                // The additional fields of the company (ADR 0118), with their own Save.
                if (c != null)
                  CustomFieldsSection(
                    entity: CustomFieldEntity.contact,
                    recordId: c.id,
                    dirty: _fieldsDirty,
                  ),
                if (_conflict) ...[
                  gap,
                  RecordConflictBanner(
                    message: l.recordConflictMessage,
                    isConflict: true,
                    onReload: _saving ? null : _reload,
                  ),
                ],
                if (_error != null) ...[
                  gap,
                  Text(
                    _error!,
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.maybePop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          onPressed: _saving || _conflict ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}

def P(id, label, em='', show='0', hide='0', left=False, center=False):
    e = f' <em>{em}</em>' if em else ''
    return {'id': id, 'html': f'<div class="pill{" l" if left else ""}{" c" if center else ""}">{label}{e}</div>', 'show': show, 'hide': hide}

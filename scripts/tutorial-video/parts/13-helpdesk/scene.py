PART='thirteen'; TITLE='Working a ticket'; SUB='Chapter 13: notes, tags, time and escalation'; HAT='Your hat: helpdesk agent'
ENDLINE='Tutorial, part thirteen: working a ticket'; NEXT='Next: custom product properties'
ITEMS=[
 P('o_note','Internal note','the customer never sees it','S.note.start+0.5','S.tag.start-0.1',center=True),
 P('o_tag','Tag: quotation','for lists and reports','S.tag.start+0.3','S.time.start-0.1',center=True),
 P('o_time','Log time','15 minutes','S.time.start+0.3','S.escalate.start-0.1',center=True),
 P('o_esc','Alt+Shift+E','escalate','S.escalate.start+0.5','S.reason.start-0.1',center=True),
 P('o_reason','Escalate to','a person or a team · a reason is required','S.reason.start+0.3','S.answers.start-0.1',center=True),
 P('o_ans','Prepared answers','per team and language','S.answers.start+0.3','S.close.start-0.1',center=True),
 P('o_close','A ticket','notes · tags · time · escalation','S.close.start','endIn+0.4',center=True),
]

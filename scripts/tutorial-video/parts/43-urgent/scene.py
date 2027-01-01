PART='forty-three'; TITLE='First things first'; SUB='Chapter 43: a helpdesk that sorts its own mail'; HAT='Your hat: helpdesk manager'
ENDLINE='Tutorial, part forty-three: first things first'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','Automation rules','Helpdesk > Helpdesk settings','S.open.start+0.5','S.rule.start-0.1',center=True),
 P('o_rule','When?','"stopped" in the subject','S.rule.start+0.5','S.actions.start-0.1',center=True),
 P('o_actions','Then?','urgent, tag "breakdown"','S.actions.start+0.5','S.mail.start-0.1',center=True),
 P('o_mail','The customer','gets a mail at once','S.mail.start+0.5','S.try.start-0.1',center=True),
 P('o_try','Try it first','a test changes nothing','S.try.start+0.5','S.monday.start-0.1',center=True),
 P('o_monday','Three mails arrive','the second one cannot wait','S.monday.start+0.5','S.list.start-0.1',center=True),
 P('o_list','The urgent one is on top','although it was not the last to arrive','S.list.start+0.5','S.ticket.start-0.1',center=True),
 P('o_ticket','One hour instead of eight','First response','S.ticket.start+0.5','S.done.start-0.1',center=True),
 P('o_done','Sorted before you looked','by your own rule','S.done.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole company at work','from the first idea to the helpdesk','S.close.start','endIn+0.4',center=True),
]
# The windows fill the middle of the screen, and the card of the tutorial the bottom right: these captions go to the top right.
EXTRA_CSS=''.join(f'#{i} .pill {{ bottom:auto; top:13vh; left:auto; right:2vw; transform:none; }}\n' for i in ('o_rule','o_actions','o_mail','o_try'))

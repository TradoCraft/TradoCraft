PART='ten'; TITLE='A new customer writes in'; SUB='Chapter 10: from e-mail to ticket to customer'; HAT='Your hats: sales and helpdesk'
ENDLINE='Tutorial, part ten: a new customer writes in'; NEXT='Next: the quotation'
ITEMS=[
 P('o_mail','Simulate customer e-mail','a real mailbox does this by itself','S.mail.start+0.5','S.helpdesk.start-0.1',center=True),
 P('o_desk','Helpdesk','every message becomes a ticket','S.helpdesk.start+0.3','S.ticket.start-0.1',center=True),
 P('o_ticket','The ticket','no customer linked yet','M.nocust.start-0.2','S.reply.start-0.1',center=True),
 P('o_reply','Reply','company name · VAT number · address','S.reply.start+0.5','S.safe.start-0.1',center=True),
 P('o_safe','Tutorial environment','mail only goes to files','S.safe.start+0.3','S.answer.start-0.1',center=True),
 P('o_answer','The answer','in the same ticket','S.answer.start+0.3','S.create.start-0.1',center=True),
 P('o_create','New customer','from the ticket','S.create.start+0.3','S.zone.start-0.1',center=True),
 # On the left: in the middle it would cover the field.
 {'id':'o_zone','html':'<div class="pill c" style="left:17vw">Price zone <em>TUT-EXPORT</em></div>','show':'S.zone.start+0.3','hide':'S.linked.start-0.1'},
 P('o_linked','Linked','ticket and customer','S.linked.start+0.3','S.close.start-0.1',center=True),
 P('o_close','E-mail → ticket → customer','','S.close.start','endIn+0.4',center=True),
]

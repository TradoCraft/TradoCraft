PART='eleven'; TITLE='The quotation'; SUB='Chapter 11: from price to quotation'; HAT='Your hat: salesperson'
ENDLINE='Tutorial, part eleven: the quotation'; NEXT='Next: the customer wants a change'
price=('<div class="card" style="top:64vh;left:34vw;right:auto"><h3>CONV-BELT-1M · zone TUT-EXPORT</h3>'
       '<div class="row" id="q1">8 × € 1.450,00</div><div class="row" id="q2" style="color:var(--amber)">€ 11.600,00</div></div>')
ITEMS=[
 P('o_open','Sales › Quotations','','S.open.start+0.5','S.create.start-0.1',center=True),
 P('o_create','New quotation','Brightwheel · 8 × CONV-BELT-1M','S.create.start+0.3','S.price.start-0.1',center=True),
 {'id':'o_price','html':price,'show':'S.price.start+0.5','hide':'S.lead.start-0.1'},
 P('o_lead','Notes','delivery about 3 weeks after order','S.lead.start+0.5','S.send.start-0.1',center=True),
 P('o_send','Mark as sent','the quotation is frozen','S.send.start+0.3','S.mail.start-0.1',center=True),
 P('o_mail','No mail is sent','use the PDF, or reply in the ticket','S.mail.start+0.3','S.close.start-0.1',center=True),
 P('o_close','A quotation','zone price · notes · frozen when sent','S.close.start','endIn+0.4',center=True),
]
LIT=[('q1','M.p1450.start'),('q2','M.total.start')]

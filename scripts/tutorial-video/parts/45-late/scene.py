PART='forty-five'; TITLE='Who still has to pay?'; SUB='Chapter 45: late customers, a reminder and a payment'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part forty-five: who still has to pay?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_old','Old invoices come along','as opening balances','S.old.start+0.5','S.aged.start-0.1',center=True),
 P('o_aged','Further right is later','Accounting > Aged balances','S.aged.start+0.5','S.minus.start-0.1',center=True),
 P('o_minus','A minus: you owe them','the credit note of part 29','S.minus.start+0.5','S.pdf.start-0.1',center=True),
 P('o_pdf','Everything on one page','in the language of the customer','S.pdf.start+0.5','S.mail.start-0.1',center=True),
 P('o_mail','A friendly reminder','Mail the statement','S.mail.start+0.5','S.pays.start-0.1',center=True),
 P('o_pays','A part is paid','500 euros arrive at the bank','S.pays.start+0.5','S.book.start-0.1',center=True),
 P('o_book','Check this','the number is right, the amount is different','S.book.start+0.5','S.again.start-0.1',center=True),
 P('o_again','740 euros are left','the list is always up to date','S.again.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole company at work','from the first idea to the last euro','S.close.start','endIn+0.4',center=True),
]

PART='forty-two'; TITLE='Who buys the most?'; SUB='Chapter 42: your own report, by mail'; HAT='Your hat: manager'
ENDLINE='Tutorial, part forty-two: who buys the most?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','A new report','Insight > Reports > New report','S.open.start+0.5','S.count.start-0.1',center=True),
 P('o_count','How many orders each?','group by customer, count the records','S.count.start+0.5','S.result.start-0.1',center=True),
 P('o_result','One line per customer','Run shows the answer','S.result.start+0.5','S.total.start-0.1',center=True),
 P('o_total','How much money?','Total, Sum, the highest first','S.total.start+0.5','S.top.start-0.1',center=True),
 P('o_top','The best customer','Brightwheel brings in almost everything','S.top.start+0.5','S.chart.start-0.1',center=True),
 P('o_chart','See it at a glance','Chart: Pie, Values: Total (sum)','S.chart.start+0.5','S.risk.start-0.1',center=True),
 P('o_risk','Good, but a risk','what if they leave?','S.risk.start+0.5','S.save.start-0.1',center=True),
 P('o_save','Keep the question','Share, then Save','S.save.start+0.5','S.pdf.start-0.1',center=True),
 P('o_pdf','For the meeting','Export PDF','S.pdf.start+0.5','S.mail.start-0.1',center=True),
 P('o_mail','Every Monday at 07:00','Scheduled mails > New schedule','S.mail.start+0.5','S.done.start-0.1',center=True),
 P('o_done','The answer comes to you','by mail, with the newest figures','S.done.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole company at work','from the first idea to the figures','S.close.start','endIn+0.4',center=True),
]
# The answer is at the bottom of the page: these captions stay at the top.
EXTRA_CSS=''.join(f'#{i} .pill {{ bottom:auto; top:13vh; left:auto; right:3vw; transform:none; }}\n' for i in ('o_result','o_top','o_chart','o_risk'))

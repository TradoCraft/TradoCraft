PART='twenty-eight'; TITLE='Tom goes to Brightwheel'; SUB='Chapter 28: a job at the customer'; HAT='Your hat: technician'
ENDLINE='Tutorial, part twenty-eight: Tom goes to Brightwheel'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_plan','New job','who goes, and what to do','S.plan.start+0.3','S.plan.start+3.5',center=True),
 P('o_begin','Start job','Tom is there','S.begin.start+0.5','S.tasks.start-0.1',center=True),
 P('o_tasks','Tasks','tick what is done','S.tasks.start+0.5','S.time.start-0.1',center=True),
 P('o_time','Log work','the last hour','S.time.start+0.5','S.part.start-0.1',center=True),
 P('o_part','Parts used','4 floor bolts','S.part.start+0.5','S.sign.start-0.1',center=True),
 P('o_sign','Customer signature','signed by Maya Okafor','S.sign.start+0.5','S.complete.start-0.1',center=True),
 P('o_complete','Complete job','write what was done','S.complete.start+0.5','S.report.start-0.1',center=True),
 P('o_report','Service report','tasks · time · parts · signature','S.report.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · serve','S.close.start','endIn+0.4',center=True),
]

PART='thirty-nine'; TITLE='Benches and work steps'; SUB='Chapter 39: where a conveyor is built, and what the work costs'; HAT='Your hat: production planner'
ENDLINE='Tutorial, part thirty-nine: benches and work steps'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_bench','The first bench','Work centres: 45 euros an hour','S.bench.start+0.5','S.second.start-0.1',center=True),
 P('o_second','A second bench','for when the first one is full','S.second.start+0.5','S.revision.start-0.1',center=True),
 P('o_revision','A new revision','Bill of materials > New revision','S.revision.start+0.5','S.steps.start-0.1',center=True),
 P('o_steps','How do you build one?','Assemble, then Test run','S.steps.start+0.5','S.steps.start+4.2',center=True),
 P('o_cost','What does the work cost?','one: 101.25 euros, ten: 60.75 each','S.cost.start+0.5','S.build.start-0.1',center=True),
 P('o_build','Build one','Build for stock','S.build.start+0.5','S.work.start-0.1',center=True),
 P('o_work','It took longer','150 minutes instead of 120','S.work.start+0.5','S.compare.start-0.1',center=True),
 P('o_compare','Planned and real','101.25 planned, 112.50 so far','S.compare.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Now the work counts too','the benches, the steps and the minutes','S.close.start','endIn+0.4',center=True),
]

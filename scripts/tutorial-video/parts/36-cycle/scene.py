PART='thirty-six'; TITLE='Count a little every day'; SUB='Chapter 36: stock that stays right all year'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part thirty-six: count a little every day'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_plan','No more counting day','Stock counts > Planned counts','S.plan.start+0.5','S.classes.start-0.1',center=True),
 P('o_classes','A, B and C','most often where the money is','S.classes.start+0.5','S.now.start-0.1',center=True),
 P('o_now','The count of today','Make a count now','S.now.start+0.5','S.first.start-0.1',center=True),
 P('o_first','Two motors?','type 2, then Check','S.first.start+0.5','S.second.start-0.1',center=True),
 P('o_second','Count again','there is the third one','S.second.start+0.5','S.accuracy.start-0.1',center=True),
 P('o_accuracy','How accurate?','3 of 4 lines right','S.accuracy.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Stock you can trust','a little counting every day','S.close.start','endIn+0.4',center=True),
]

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Return one or two target creature and/or planeswalker cards from your graveyard to your hand.",
            targets: TargetPlan::between(
                1,
                2,
                TargetRule::in_your_graveyard(CREATURE_KIND | PLANESWALKER_KIND),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Put two +1/+1 counters on target creature you control. It gains lifelink until end of turn.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::LIFELINK,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};

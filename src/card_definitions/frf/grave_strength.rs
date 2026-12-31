pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
            },
        ],
    ),
    ..CardRules::EMPTY
};

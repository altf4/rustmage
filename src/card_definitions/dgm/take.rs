pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentStat {
                group: 0,
                value: StatValue::SourceCounters(CounterKind::PlusOne),
            }),
            Instruction::RemoveCountersOfKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::MovedCount,
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20006)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

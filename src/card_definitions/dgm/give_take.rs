pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::SelectGroup(1),
            Instruction::RememberCount(AmountValue::TargetPermanentStat {
                group: 1,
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
        split_faces: Some([
            Card::from_catalogue_id(20007),
            Card::from_catalogue_id(20008),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

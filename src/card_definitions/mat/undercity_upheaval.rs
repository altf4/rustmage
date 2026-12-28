pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::creature_you_control(),
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::DistributeCountersScaled {
                kind: CounterKind::PlusOne,
                total: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                })),
            },
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};

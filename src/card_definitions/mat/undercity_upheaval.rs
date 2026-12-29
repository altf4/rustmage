pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::creature_you_control(),
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::DistributeCounters {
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
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};

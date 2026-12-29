pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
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

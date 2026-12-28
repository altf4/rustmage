pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 1,
            max: 3,
        }),
        &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(3),
            kind: CounterKind::PlusOne,
        }],
    ),
    ..CardRules::EMPTY
};

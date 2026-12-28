pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
        ]),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetCreaturePower,
                minimum: 4,
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

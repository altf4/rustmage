// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 1,
            },
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};

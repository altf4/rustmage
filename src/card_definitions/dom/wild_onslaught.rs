pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                2,
            ),
            Instruction::Skip(1),
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

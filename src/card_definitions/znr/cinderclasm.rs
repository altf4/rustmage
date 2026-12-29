const CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter::CREATURE];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::damage_group(CREATURES, AmountValue::Fixed(2)),
            Instruction::Skip(1),
            Instruction::damage_group(CREATURES, AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

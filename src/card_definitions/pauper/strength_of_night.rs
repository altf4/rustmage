pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 1),
            Instruction::IfKicked { skip: 1 },
            Instruction::affect_group(
                &[BattlefieldFilter {
                    subtype: Some("Zombie"),
                    ..BattlefieldFilter::YOUR_CREATURE
                }],
                BattlefieldGroupEffect::Grow {
                    power: 2,
                    toughness: 2,
                    amount: AmountValue::Fixed(1),
                },
            ),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

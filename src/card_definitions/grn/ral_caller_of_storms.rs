pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::between(1, 3, TargetRule::Any),
            &[Instruction::DamageDivided {
                total: AmountValue::Fixed(3),
                remember_creatures: false,
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::draw(7),
                Instruction::damage_group(
                    BattlefieldGroup::OPPOSING_CREATURES,
                    AmountValue::Fixed(7),
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

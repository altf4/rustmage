pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Untap {
                    power: 1,
                    toughness: 1,
                    keywords: Keywords::NONE,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Named(&["Human", "Soldier"]),
                        base: Some((5, 5)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 2),
                Instruction::affect_group(
                    BattlefieldGroup::OPPOSING_CREATURES,
                    BattlefieldGroupEffect::Tap,
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

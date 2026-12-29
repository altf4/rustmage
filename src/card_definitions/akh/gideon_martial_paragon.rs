const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Untap {
                    power: 1,
                    toughness: 1,
                    keywords: Keywords::NONE,
                },
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Human", "Soldier"]),
                        base: Some((5, 5)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-10),
            program: &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 2),
                Instruction::affect_group(
                    BattlefieldGroup::OPPOSING_CREATURES,
                    BattlefieldGroupEffect::Tap,
                ),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};

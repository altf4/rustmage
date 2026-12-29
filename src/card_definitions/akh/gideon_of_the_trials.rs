const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: one(object(PERMANENT_KINDS)),
            program: &[Instruction::PreventDamageFromTargetsUntilNextTurn],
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
                        base: Some((4, 4)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[Instruction::CreateEmblem(Card(17527))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};

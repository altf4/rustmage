pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(object(PERMANENT_KINDS)),
            &[Instruction::PreventDamageFromTargetsUntilNextTurn],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Named(&["Human", "Soldier"]),
                        base: Some((4, 4)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(17527))],
        ),
    ],
    ..CardRules::EMPTY
};

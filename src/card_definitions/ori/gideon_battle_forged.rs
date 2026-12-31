pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
            &[Instruction::RequireTargetsAttackSourcePlaneswalkerNextTurn],
        ),
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::CREATURE),
            &[
                Instruction::GrantKeywordsUntilNextTurn {
                    subject: Subject::Targets,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
                Instruction::Untap(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Human", "Soldier"]),
                        base: Some((4, 4)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

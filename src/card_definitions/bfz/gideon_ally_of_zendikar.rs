pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&[
                            "Human", "Soldier", "Ally",
                        ]),
                        base: Some((5, 5)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: None,
                    base_size: None,
                },
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(18394), 1)],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(18695))],
        ),
    ],
    ..CardRules::EMPTY
};

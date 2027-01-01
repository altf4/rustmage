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
                    mode: AnimationTypeMode::ReplaceWithCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                        base: Some((4, 4)),
                        keywords: Keywords::FLYING
                            .union(Keywords::INDESTRUCTIBLE)
                            .union(Keywords::HASTE),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: Some(colors::RED),
                    base_size: None,
                },
                // A nonlegendary copy also becomes legendary until cleanup.
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddLegendary,
                    spec: &AnimationSpec::UNTIL_END_OF_TURN,
                    colors: None,
                    base_size: None,
                },
            ],
        ),
        ActivatedAbility::loyalty(-3, one(TargetRule::CREATURE), &[Instruction::damage(4)]),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(19317))],
        ),
    ],
    ..CardRules::EMPTY
};

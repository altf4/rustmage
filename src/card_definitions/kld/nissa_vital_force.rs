pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::AnimateTargetsUntilNextTurn {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: (5, 5),
                    keywords: Keywords::HASTE,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(17852))],
        ),
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::TargetStatsUntilNextTurn {
                power: -2,
                toughness: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(18870))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

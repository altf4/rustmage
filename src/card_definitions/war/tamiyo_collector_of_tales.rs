pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::ChooseCardName { nonland: true },
                Instruction::RevealNamedTopToHandOthersToGraveyard(4),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::in_your_graveyard(0)),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
            &[Instruction::BlinkUntilOwnersEndStep],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(6676), 1)],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::SacrificeCreaturesExceptOneChosenForEachPlayer],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourcePlaneswalkerAttackLimit],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

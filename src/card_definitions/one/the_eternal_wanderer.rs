const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::BlinkUntilOwnersEndStep],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[Instruction::create_tokens(Card(6676), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-4),
            program: &[Instruction::SacrificeCreaturesExceptOneChosenForEachPlayer],
            ..LOYALTY
        },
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

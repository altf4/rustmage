pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GraveyardCreatureScavenge(0)],
    }],
    activated: &[
        ActivatedAbility::GRANTED_SCAVENGE,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::ZERO
            },
            &[Instruction::Regenerate(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};

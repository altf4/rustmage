pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledInstantSorceryKeywords(
            Keywords::LIFELINK,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Red]),
                ManaCost::with_symbols(2, &[ChoiceColor::Red; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]))
        },
        &[Instruction::ReturnNextHandInstantSorceryOnResolution],
    )],
    ..CardRules::EMPTY
};

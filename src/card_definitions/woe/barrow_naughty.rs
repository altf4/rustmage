pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    subtype: Some("Faerie"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

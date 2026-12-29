pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::QualifiedHexproof(
            SourceCharacteristicFilter::Planeswalker,
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};

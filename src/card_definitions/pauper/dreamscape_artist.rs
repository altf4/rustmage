pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeAndDiscardCard,
                filter: SacrificeFilter::LAND,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            2,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};

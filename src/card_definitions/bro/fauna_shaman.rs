pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana_and_tap(ManaCost::GREEN)
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Creature,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(1),
                filter: SacrificeFilter::CREATURE,
            }),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(1),
                    filter: SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::CREATURE
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};

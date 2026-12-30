pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(3),
                    filter: SacrificeFilter {
                        subtype: Some("Zombie"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::draw(1),
                Instruction::LoseLife(PlayerSet::Controller, AmountValue::Fixed(1)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

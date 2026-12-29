pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            &[Instruction::AddMana(ManaProduction::colorless(3))],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    tap: true,
                    ..ActivationCost::mana(generic(2))
                },
                &[Instruction::create_tokens(Card::from_catalogue_id(6974), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana_and_tap(ManaCost::BLACK)
            },
            &[Instruction::AddMana(ManaProduction::colorless(3))],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    ..ActivationCost::mana_and_tap(generic(2))
                },
                &[Instruction::create_tokens(Card::from_catalogue_id(6974), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                })),
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                life: 1,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::create_tokens(Card(5317), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    ..CardRules::EMPTY
};

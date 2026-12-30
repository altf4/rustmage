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
                ..ActivationCost::mana_and_tap(generic(2))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::mana_and_tap(generic(3))
            },
            &[Instruction::create_tokens(Card(5317), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    ..CardRules::EMPTY
};

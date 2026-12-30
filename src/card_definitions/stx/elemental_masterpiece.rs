pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(8983), 2)],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Red]),
                    ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
                ],
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        )
    }],
    ..CardRules::EMPTY
};

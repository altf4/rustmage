pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
        },
        &[Instruction::create_tokens(Card(5342), 2)],
    )],
    ..CardRules::EMPTY
};

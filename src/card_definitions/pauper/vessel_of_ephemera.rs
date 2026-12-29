pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            .with_self_sacrifice(),
        &[Instruction::create_tokens(Card(5342), 2)],
    )],
    ..CardRules::EMPTY
};

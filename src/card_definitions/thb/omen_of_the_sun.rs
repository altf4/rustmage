pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tokens(Card(5241), 2),
        Instruction::gain_life(2),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
        },
        &[Instruction::scry(2)],
    )],
    ..CardRules::EMPTY
};

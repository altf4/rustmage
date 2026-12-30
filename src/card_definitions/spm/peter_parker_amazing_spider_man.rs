pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5544),
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
            )),
            &[Instruction::TransformSource],
        )
    }],
    ..CardRules::EMPTY
};

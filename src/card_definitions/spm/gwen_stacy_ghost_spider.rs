pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::exile_for_play(
        AmountValue::Fixed(1),
        ExileWindow::WhileSourceControlled,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Red],
            )),
            &[Instruction::TransformSource],
        )
    }],
    ..CardRules::EMPTY
};

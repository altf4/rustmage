pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(6973),
        1,
    )])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        2,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};

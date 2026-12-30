pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::discard_from(
        PlayerSet::Each,
        AmountValue::Fixed(1),
    )])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

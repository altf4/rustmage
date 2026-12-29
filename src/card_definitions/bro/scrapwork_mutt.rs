pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::discard_up_to_draw(1),
    ])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};

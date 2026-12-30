pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 1,
    ))],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::lose_life(1),
    ])],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

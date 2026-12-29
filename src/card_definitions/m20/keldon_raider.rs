pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 1,
    ))],
    ..CardRules::EMPTY
};

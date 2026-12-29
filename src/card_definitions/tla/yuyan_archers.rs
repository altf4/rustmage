pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 1,
    ))],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};

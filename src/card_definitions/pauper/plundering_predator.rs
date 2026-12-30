pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 1,
    ))],
    ..CardRules::EMPTY
};

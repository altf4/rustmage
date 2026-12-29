pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::discard_up_to_draw(1),
    ])],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};

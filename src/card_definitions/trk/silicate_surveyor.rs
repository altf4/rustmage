// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::exile_and_play_through_next_turn(1),
    ])],
    ..CardRules::EMPTY
};

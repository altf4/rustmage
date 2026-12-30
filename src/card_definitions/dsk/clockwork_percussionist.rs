pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::exile_and_play_through_next_turn(1),
    ])],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};

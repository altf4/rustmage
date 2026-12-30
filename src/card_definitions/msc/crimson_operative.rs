pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::enters(&[Instruction::exile_and_play_through_next_turn(1)]),
    ],
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::enters(&[Instruction::exile_and_play_this_turn(1)]),
    ],
    ..CardRules::EMPTY
};

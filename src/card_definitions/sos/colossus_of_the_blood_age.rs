// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::damage_players(PlayerSet::Opponent, 3),
            Instruction::gain_life(3),
        ]),
        TriggeredAbility::dies(&[Instruction::DiscardThenDraw {
            players: PlayerSet::Controller,
            count: DiscardCount::Any,
            bonus: 1,
        }]),
    ],
    ..CardRules::EMPTY
};

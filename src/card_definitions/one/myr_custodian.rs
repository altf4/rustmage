pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::scry(2),
        Instruction::may_for(PlayerSet::Opponent, 1),
        Instruction::ArrangeLibrary {
            player: PlayerSet::Opponent,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(1),
        },
    ])],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::ArrangeLibrary {
        player: PlayerSet::Controller,
        operation: LibraryArrangement::Scry,
        amount: AmountValue::Stat(StatValue::PartySize),
    }])],
    ..CardRules::EMPTY
};

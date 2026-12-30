pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::ArrangeLibrary {
        player: PlayerSet::Controller,
        operation: LibraryArrangement::Scry,
        amount: AmountValue::SourcePower,
    }])],
    extras: &CardExtras {
        prototype: Some(Card(6956)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

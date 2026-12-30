// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(2),
            result: LibraryExile::Remember,
        },
        Instruction::GrantRememberedExilePlayAllowanceUntilNextEndStep,
    ])],
    ..CardRules::EMPTY
};

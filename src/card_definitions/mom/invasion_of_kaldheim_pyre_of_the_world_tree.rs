pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 4,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileHandDraw,
        Instruction::GrantExiled(ExileGrant::play(ExileWindow::ThroughNextTurn)),
    ])],
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::damage_players(PlayerSet::Controller, 1),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};

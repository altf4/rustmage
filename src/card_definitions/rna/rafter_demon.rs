// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfSpectacleEnters,
        &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandCardName),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentCastsChosenName,
        &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(3)),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CreatureEntriesThisTurn { other: false }, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1), Instruction::gain_life(2)],
    )],
    extras: &CardExtras {
        web_slinging_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

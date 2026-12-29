pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledPermanentEntry(1 | 32),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

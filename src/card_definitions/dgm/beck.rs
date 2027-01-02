pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::AnyCreatureEntry,
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19970)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

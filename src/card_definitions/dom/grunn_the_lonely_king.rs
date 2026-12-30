pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksAlone,
        &[Instruction::double_stats(Subject::Source)],
    )],
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_entry_counters: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

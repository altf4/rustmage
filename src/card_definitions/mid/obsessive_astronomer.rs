pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DayNightChanged,
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(2)],
    }],
    ..CardRules::EMPTY
};

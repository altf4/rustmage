pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DayNightChanged,
        targets: TargetPlan::NONE,
        program: &[Instruction::DiscardUpToDraw { maximum: 2 }],
    }],
    ..CardRules::EMPTY
};

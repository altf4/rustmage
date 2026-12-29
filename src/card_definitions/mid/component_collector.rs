pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DayNightChanged,
        targets: one(TargetRule::NONLAND_PERMANENT),
        program: &[Instruction::May { skip: 1 }, Instruction::TapOrUntap],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DayNightChanged,
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    }],
    ..CardRules::EMPTY
};

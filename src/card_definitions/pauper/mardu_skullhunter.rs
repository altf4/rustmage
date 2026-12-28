pub(in crate::cards) const RULES: CardRules = CardRules {
    entry: EntryTapped::Always,
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Attacked,
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};

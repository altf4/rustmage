pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::mill(PlayerSet::Targeted, 4)],
    }],
    ..CardRules::EMPTY
};

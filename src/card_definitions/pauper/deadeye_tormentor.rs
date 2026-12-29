pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Attacked,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};

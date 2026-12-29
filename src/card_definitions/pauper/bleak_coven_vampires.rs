pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 3),
        },
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::gain_life(4),
        ],
    }],
    ..CardRules::EMPTY
};

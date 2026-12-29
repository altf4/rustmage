pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 1),
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | ARTIFACT_KIND,
        )),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    ..CardRules::EMPTY
};

// Direct complete typed Oracle implementation using the shared counter core.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on Mister Hyde.",
                targets: TargetPlan::NONE,
                program: &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Remove a counter from a creature you control. If you do, draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::RemoveCreatureCounterThenDraw],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

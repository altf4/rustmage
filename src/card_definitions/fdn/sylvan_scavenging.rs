// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Create a 3/3 green Raccoon creature token if you control a creature with power 4 or greater.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::If {
                        guard: StepGuard::Threshold {
                            value: StepValue::GreatestCreaturePower,
                            minimum: Some(4),
                            maximum: None,
                        },
                        skip: 1,
                    },
                    Instruction::create_tokens(Card(5336), 1),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

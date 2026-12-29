// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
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
                        guard: StepGuard::at_least(
                            StatValue::ControlledCreaturePowerAtLeast {
                                minimum: 4,
                                other: false,
                            },
                            1,
                        ),
                        skip: 1,
                    },
                    Instruction::create_tokens(Card(5336), 1),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

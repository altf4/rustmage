pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::ControlledCreatureDiedThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Abzan", "Mardu"])),
        entry_mode_triggers: &[(0, 0), (1, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

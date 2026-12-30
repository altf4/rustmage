pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ControlledCreatureDiedThisTurn, 1),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Abzan", "Mardu"])),
        entry_mode_triggers: &[(0, 0), (1, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

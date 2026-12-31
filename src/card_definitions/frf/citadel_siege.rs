pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::Opponent,
            },
            targets: one(TargetRule::permanent(
                CREATURE_KIND,
                TargetRelation::ActivePlayer,
            )),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Khans", "Dragons"])),
        entry_mode_triggers: &[(0, 0), (1, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

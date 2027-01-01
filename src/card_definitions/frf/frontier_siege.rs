pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AtStep {
                step: TriggerStep::MainPhases,
                relation: CastRelation::You,
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                2,
            ))],
        ),
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::CreatureWithKeyword(
                Keywords::FLYING,
            )),
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::may(1),
                Instruction::FightEventCreatureWithTarget(0),
            ],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Khans", "Dragons"])),
        entry_mode_triggers: &[(0, 0), (1, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

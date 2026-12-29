pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ])]),
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::DungeonsCompleted(None), 1),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Bird"]),
                    base: Some((1, 1)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        },
    ],

    ..CardRules::EMPTY
};

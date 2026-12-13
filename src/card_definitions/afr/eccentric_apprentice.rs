pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::DungeonsCompleted(None),
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Bird"]),
                base: Some((1, 1)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            })],
        },
    ],

    ..CardRules::EMPTY
};

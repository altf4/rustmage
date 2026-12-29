// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::Expression {
                value: StatValue::ControllerSpeed,
                minimum: Some(4),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: one(TargetRule::CreatureOrVehicle(CastRelation::You)),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};

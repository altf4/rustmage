pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::Expression {
                value: StatValue::SurveilledThisTurn,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SourceCombatDamageToPlayer,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::SurveilledThisTurn,
            keywords: Keywords::DEATHTOUCH,
        }],
    }],
    ..CardRules::EMPTY
};

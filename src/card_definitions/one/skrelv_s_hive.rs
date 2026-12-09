pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::Controller, 1),
            Instruction::CreateTokens {
                token: Card(6677),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledToxicCreatureKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};

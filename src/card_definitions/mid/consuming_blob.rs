const STATS: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
        multiplier: 1,
        offset: 0,
    }),
    toughness: Some(StatExpr {
        value: StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
        multiplier: 1,
        offset: 1,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8114),
            amount: 1,
            tapped: false,
        }],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

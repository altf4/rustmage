pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledLegendaryCreatureScaling {
            value: StatValue::LegendaryCreaturesYouControl,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Legendary,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUntilLesserLegendaryCastFree],
    }],
    ..CardRules::EMPTY
};

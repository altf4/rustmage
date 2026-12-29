pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ConditionalAdditionalLandPlays {
            condition: StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                other: true,
                ..CountFilter::controlled(0)
            }),
            amount: 1,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
        ],
    }],
    ..CardRules::EMPTY
};

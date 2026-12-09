pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ManaSpentAboveSourcePower(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(
            0,
            CastFilter::AnyOf(&[CastFilter::Colorless, CastFilter::Artifact]),
        )],
    }],
    extras: &CardExtras {
        cast_timing_grants: &[CastFilter::AnyOf(&[
            CastFilter::Colorless,
            CastFilter::Artifact,
        ])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

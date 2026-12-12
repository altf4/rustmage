pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastMatchingSourceCounters {
            relation: CastRelation::You,
            kind: CounterKind::Soul,
            offset: 1,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Soul,
                amount: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5618),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::SourceCounterBonus {
            kind: CounterKind::Soul,
            minimum: 5,
            filter: CreatureFilter {
                relation: 0,
                other: false,
                subtype: Some("Spirit"),
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            stats: Stats {
                power: 3,
                toughness: 3,
            },
        }],
    }],
    ..CardRules::EMPTY
};

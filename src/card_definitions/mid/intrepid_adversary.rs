pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::SourceCounters(CounterKind::Valor),
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    generic: 1,
                    colored: [1, 0, 0, 0, 0, 0],
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Valor,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};

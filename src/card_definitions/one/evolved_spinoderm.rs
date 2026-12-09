const OIL: StatValue = StatValue::SourceCounters(CounterKind::Oil);
const HAS_HEXPROOF: StatValue = StatValue::AtLeast {
    value: &OIL,
    minimum: 3,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: HAS_HEXPROOF,
                keywords: Keywords::HEXPROOF,
            },
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::Not(&HAS_HEXPROOF),
                keywords: Keywords::TRAMPLE,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Oil,
                skip: 0,
            },
            Instruction::If {
                guard: StepGuard::Expression {
                    value: OIL,
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 1,
            },
            Instruction::SacrificeSource,
        ],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 4)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

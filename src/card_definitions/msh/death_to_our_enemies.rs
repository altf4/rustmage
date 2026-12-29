// Directly authored from the complete pinned Oracle and XMage Plan implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[
                Instruction::create_tapped_tokens(Card(5302), 1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 4,
            },
            &[
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 2 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::between(1, 2, TargetRule::Any),
            program: &[Instruction::DamageDivided {
                total: AmountValue::Fixed(7),
                remember_creatures: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};

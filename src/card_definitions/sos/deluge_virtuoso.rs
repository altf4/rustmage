pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ManaSpent {
                minimum: 0,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::InstantSorcery,
                    ordinal: None,
                },
            },
            &[
                Instruction::IfManaSpent {
                    minimum: None,
                    maximum: Some(4),
                    skip: 1,
                },
                Instruction::grow(Subject::Source, 1, 1),
                Instruction::IfManaSpent {
                    minimum: Some(5),
                    maximum: None,
                    skip: 1,
                },
                Instruction::grow(Subject::Source, 2, 2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

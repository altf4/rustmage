pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Enchantment,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    guard: StepGuard::OwnedPermanentTypePutIntoGraveyardThisTurn(32),
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayIfSourceInZone {
                    zone: TargetZone::Graveyard,
                    skip: 1,
                },
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        },
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Vehicle"),
            })),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnTargets(ReturnSpec::OWNER),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: true,
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};

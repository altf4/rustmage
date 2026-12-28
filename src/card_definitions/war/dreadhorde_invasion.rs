// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::lose_life(1),
                Instruction::ensure_army(Card::from_catalogue_id(11159)),
                Instruction::amass(&["Zombie"], 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksMatching {
                filter: CreatureFilter {
                    subtype: Some("Zombie"),
                    tokens: Some(true),
                    ..CreatureFilter::YOURS
                },
                power_min: 6,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::LIFELINK,
            }],
        },
    ],
    ..CardRules::EMPTY
};

// Authored from pinned Oracle and official release notes; no XMage card class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureEnters {
                relation: CastRelation::You,
                other: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::scry(1),
                Instruction::put_counters(Subject::Source, CounterKind::Plan, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Plan,
                threshold: 4,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SacrificeSource,
                Instruction::draw(1),
                Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    1,
                ),
            ],
        },
    ],
    ..CardRules::EMPTY
};

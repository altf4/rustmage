pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::OtherThanEventObject {
                base: &TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                    predicate: &TargetPredicate::ManaValueAtMostSourcePower,
                },
                excluded: None,
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

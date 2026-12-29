pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            },
        ),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Homunculus"]),
                    base: Some((0, 0)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::Permanent,
                },
            ),
        ],
    }],
    ..CardRules::EMPTY
};

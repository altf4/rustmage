// Tezzeret's command-zone emblem, from pinned Oracle and XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::your_permanent(16)),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
            Instruction::AnimateNoncreatureTargets(AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Robot"]),
                base: Some((0, 0)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

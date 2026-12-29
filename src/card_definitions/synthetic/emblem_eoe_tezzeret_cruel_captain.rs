// Tezzeret's command-zone emblem, from pinned Oracle and XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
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

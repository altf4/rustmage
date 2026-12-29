pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(
            CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
        )),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Untap(Subject::Targets),
            Instruction::AnimateNoncreatureTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((0, 0)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

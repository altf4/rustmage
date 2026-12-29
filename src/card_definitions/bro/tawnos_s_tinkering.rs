pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(
            CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
        )),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Untap(Subject::Targets),
            Instruction::AnimateNoncreatureTargets(AnimationSpec {
                base: Some((0, 0)),
                ..AnimationSpec::PERMANENT
            }),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ARTIFACT_KIND),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
            ),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10394)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

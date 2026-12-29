pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(LAND_KIND),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 7),
            Instruction::AnimateNoncreatureTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Fungus"]),
                base: Some((0, 0)),
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            }),
        ],
    )],
    ..CardRules::EMPTY
};

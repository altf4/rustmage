pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(LAND_KIND),
            predicate: &TargetPredicate::Snow,
        }),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: Some((4, 4)),
                keywords: Keywords::HEXPROOF.union(Keywords::HASTE),
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    ..CardRules::EMPTY
};

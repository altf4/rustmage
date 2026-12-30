pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::RED),
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Vampire"),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};

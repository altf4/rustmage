pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Nonattacking,
        }),
        &[
            Instruction::Untap,
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};

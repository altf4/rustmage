pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Blocking,
        }),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 3,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};

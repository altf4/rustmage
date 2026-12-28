pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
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

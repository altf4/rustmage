pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -7,
            toughness: 0,
        }],
    ),
    ..CardRules::EMPTY
};

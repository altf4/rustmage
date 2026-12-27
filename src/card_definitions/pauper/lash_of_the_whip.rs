pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -4,
            toughness: -4,
        }],
    ),
    ..CardRules::EMPTY
};

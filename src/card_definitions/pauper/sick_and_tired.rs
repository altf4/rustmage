pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 2,
            max: 2,
        }),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};

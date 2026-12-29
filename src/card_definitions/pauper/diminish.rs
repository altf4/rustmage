pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(1),
            toughness: Some(1),
        }],
    ),
    ..CardRules::EMPTY
};

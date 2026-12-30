pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(0),
            toughness: Some(0),
        }],
    ),
    ..CardRules::EMPTY
};

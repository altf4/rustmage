pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(1),
            toughness: Some(1),
        }],
    ),
    ..CardRules::EMPTY
};

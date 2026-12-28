pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(0),
                toughness: Some(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};

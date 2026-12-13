pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: 0,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),

    ..CardRules::EMPTY
};

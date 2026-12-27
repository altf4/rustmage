pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            },
            Instruction::DestroyTargetsWithSubtype("Cyclops"),
        ],
    ),
    ..CardRules::EMPTY
};

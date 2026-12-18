pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 1,
            },
            Instruction::GrowOtherThanTargetedControlledCreatures {
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

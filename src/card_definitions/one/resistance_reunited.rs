pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantControlledEquippedCreatures(Keywords::INDESTRUCTIBLE),
        ],
    ),
    ..CardRules::EMPTY
};

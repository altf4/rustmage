pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(5),
            Instruction::AddMana(ManaProduction::Fixed([1, 1, 0, 1, 0, 0])),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

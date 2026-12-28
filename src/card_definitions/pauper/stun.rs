pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PreventTargetsBlockingThisTurn,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

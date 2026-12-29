pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[Instruction::DESTROY, Instruction::gain_life(4)],
    ),
    ..CardRules::EMPTY
};

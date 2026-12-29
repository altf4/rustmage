pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ReturnToHand, Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};

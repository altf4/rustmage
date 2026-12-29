pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(0)),
        &[Instruction::ReturnToHand, Instruction::gain_life(4)],
    ),
    ..CardRules::EMPTY
};

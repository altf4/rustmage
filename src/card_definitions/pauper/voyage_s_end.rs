pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ReturnToHand, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};

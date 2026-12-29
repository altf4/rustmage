pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ReturnToHand, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};

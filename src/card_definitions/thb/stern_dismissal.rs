pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(1 | 32)),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

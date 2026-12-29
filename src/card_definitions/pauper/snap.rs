pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ReturnToHand, Instruction::UntapLands(2)],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ReturnToHand, Instruction::UntapLands(2)],
    ),
    ..CardRules::EMPTY
};

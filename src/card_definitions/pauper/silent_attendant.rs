pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::gain_life(1)])],
    ..CardRules::EMPTY
};

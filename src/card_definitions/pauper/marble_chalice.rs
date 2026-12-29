pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::gain_life(1)])],
    ..CardRules::EMPTY
};

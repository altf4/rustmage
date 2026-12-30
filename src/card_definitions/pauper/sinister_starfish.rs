pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::surveil(1)])],
    ..CardRules::EMPTY
};

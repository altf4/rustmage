pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::colorless(2),
    )])],
    ..CardRules::EMPTY
};

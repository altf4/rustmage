pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed([0, 1, 0, 0, 1, 0]),
    )])],
    ..CardRules::EMPTY
};

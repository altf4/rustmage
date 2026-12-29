pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::SourcePower { color: 4 },
    )])],
    ..CardRules::EMPTY
};

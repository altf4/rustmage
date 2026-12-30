pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::DistinctColorPair { amount: 1 },
    )])],
    ..CardRules::EMPTY
};

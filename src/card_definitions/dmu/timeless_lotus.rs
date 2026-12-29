pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed([1, 1, 1, 1, 1, 0]),
    )])],
    ..CardRules::EMPTY
};

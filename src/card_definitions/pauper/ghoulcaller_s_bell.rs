pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::mill(
        PlayerSet::Each,
        1,
    )])],
    ..CardRules::EMPTY
};

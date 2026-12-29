pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::CommanderIdentity,
    )])],
    ..CardRules::EMPTY
};

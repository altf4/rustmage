pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileCreaturesUntilSourceLeaves { minimum_power: 5 },
    ])],
    ..CardRules::EMPTY
};

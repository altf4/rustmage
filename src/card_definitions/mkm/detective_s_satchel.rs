pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateTokensRepeated {
            token: Card(5296),
            amount: AmountValue::Fixed(2),
        },
    ])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ArtifactSacrificedThisTurn, 1),
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card(5266), 1)])
    }],
    ..CardRules::EMPTY
};

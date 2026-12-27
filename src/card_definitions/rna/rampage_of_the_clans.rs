pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyKindsRememberControllers(16 | 32),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(11421)),
        ],
    ),
    ..CardRules::EMPTY
};

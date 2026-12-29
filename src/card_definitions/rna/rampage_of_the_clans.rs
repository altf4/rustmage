pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyKindsRememberControllers(ARTIFACT_KIND | ENCHANTMENT_KIND),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(11421)),
        ],
    ),
    ..CardRules::EMPTY
};

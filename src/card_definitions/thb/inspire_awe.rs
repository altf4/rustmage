pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventCombatDamageExceptEnchantedOrEnchantmentCreaturesThisTurn,
            Instruction::Scry(2),
        ],
    ),
    ..CardRules::EMPTY
};

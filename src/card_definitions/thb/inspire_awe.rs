pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventCombatDamageExceptEnchantedOrEnchantmentCreaturesThisTurn,
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventAllCreatureDamageThisTurn,
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HEXPROOF),
        ],
    ),
    ..CardRules::EMPTY
};

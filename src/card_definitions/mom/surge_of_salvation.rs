pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PlayerHexproofThisTurn,
            Instruction::GrantPermanentsThisTurn(Keywords::HEXPROOF),
            Instruction::PreventControlledCreatureDamageFromColorsThisTurn(
                colors::BLACK | colors::RED,
            ),
        ],
    ),
    ..CardRules::EMPTY
};

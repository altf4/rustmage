pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 1),
            Instruction::PlayerHexproofThisTurn,
            Instruction::GrantPermanentsThisTurn(Keywords::HEXPROOF),
        ],
    ),
    ..CardRules::EMPTY
};

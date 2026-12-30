pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::ExileTargetsPlayForOwnersWithOpponentSurcharge(
            printed_nonzero!(2),
        )],
    ),

    ..CardRules::EMPTY
};

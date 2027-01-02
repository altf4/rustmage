pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::ProhibitPlayersCastingThisTurn(PlayerSet::TargetController),
        ],
    ),
    ..CardRules::EMPTY
};

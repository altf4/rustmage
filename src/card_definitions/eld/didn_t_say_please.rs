pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

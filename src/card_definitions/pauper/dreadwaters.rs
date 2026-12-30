pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::Stat(StatValue::CONTROLLER_LANDS)),
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

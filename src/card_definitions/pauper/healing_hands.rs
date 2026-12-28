pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

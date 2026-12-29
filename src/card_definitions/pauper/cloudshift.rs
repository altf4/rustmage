pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::BlinkImmediatelyUnderController { tapped: false }],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::LookTargetHand, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};

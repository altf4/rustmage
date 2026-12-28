pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::SetTargetBasicLandTypeUntilCleanup,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

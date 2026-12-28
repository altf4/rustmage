pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::SetTargetBasicLandTypeUntilCleanup,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

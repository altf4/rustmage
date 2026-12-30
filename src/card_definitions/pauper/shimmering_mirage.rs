pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::SetTargetBasicLandTypeUntilCleanup,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

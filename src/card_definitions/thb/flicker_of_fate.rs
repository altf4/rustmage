pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 32)),
        &[Instruction::BlinkFollowingPublicMove { all_groups: false }],
    ),
    ..CardRules::EMPTY
};

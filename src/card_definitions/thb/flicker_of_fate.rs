pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[Instruction::BlinkFollowingPublicMove { all_groups: false }],
    ),
    ..CardRules::EMPTY
};

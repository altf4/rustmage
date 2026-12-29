pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::your_permanent(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[Instruction::PROTECTION_FROM_COLOR],
    )],
    ..CardRules::EMPTY
};

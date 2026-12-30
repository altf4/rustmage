pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, object(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};

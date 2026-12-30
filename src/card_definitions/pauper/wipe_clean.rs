pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ENCHANTMENT), &[Instruction::EXILE]),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};

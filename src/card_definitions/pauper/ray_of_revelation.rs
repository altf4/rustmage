pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ENCHANTMENT), &[Instruction::DESTROY]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::GREEN),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

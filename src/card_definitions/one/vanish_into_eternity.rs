pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::NONLAND_PERMANENT), &[Instruction::Exile]),
    extras: &CardExtras {
        target_cost_increase: Some(&TargetSpellIncrease {
            rule: TargetRule::CREATURE,
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

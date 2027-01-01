pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(3),
            Instruction::IfTargetKinds {
                group: 0,
                kinds: ENCHANTMENT_KIND,
                skip: 1,
            },
            Instruction::DamageTargetController(3),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreaturePowerDamageAny {
            source: 0,
            recipient: 0,
        }],
    ),

    ..CardRules::EMPTY
};

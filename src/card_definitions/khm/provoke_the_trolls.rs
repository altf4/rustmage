pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageRememberCreatures(3),
            Instruction::GrowRememberedDamagedCreatures {
                power: 5,
                toughness: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};

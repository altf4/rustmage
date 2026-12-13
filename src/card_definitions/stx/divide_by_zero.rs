pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 1,
                max_mana: u32::MAX,
            },
            TargetRule::SpellCharacteristics {
                colors: 0,
                min_mana: 1,
                max_mana: u64::MAX,
            },
        ])),
        &[
            Instruction::ReturnSpellToHand,
            Instruction::ReturnToHand,
            Instruction::Learn,
        ],
    ),
    ..CardRules::EMPTY
};

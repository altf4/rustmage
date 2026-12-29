pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Object(ObjectTarget {
                min_mana: 1,
                ..ObjectTarget::ANY
            }),
            TargetRule::SpellCharacteristics {
                colors: 0,
                min_mana: 1,
                max_mana: u64::MAX,
            },
        ])),
        &[
            Instruction::ReturnSpellToHand,
            Instruction::RETURN_TO_HAND,
            Instruction::Learn,
        ],
    ),
    ..CardRules::EMPTY
};

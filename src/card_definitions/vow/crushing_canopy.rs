pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature with flying",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy target enchantment",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 32,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal one damage",
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(1)],
        },
        SpellMode {
            text: "Destroy an artifact",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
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

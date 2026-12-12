pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 3 damage to target creature or planeswalker.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 65,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::Damage(3)],
        },
        SpellMode {
            text: "Discard up to two cards, then draw that many cards.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardUpToDraw { maximum: 2 }],
        },
    ]),
    ..CardRules::EMPTY
};

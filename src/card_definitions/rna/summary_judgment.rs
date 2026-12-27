pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: true,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::Damage(5),
            Instruction::Skip(1),
            Instruction::Damage(3),
        ],
    ),
    ..CardRules::EMPTY
};

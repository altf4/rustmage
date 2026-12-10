pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16 | 32)), &[Instruction::Exile]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        }),
        kicked_targets: Some(one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

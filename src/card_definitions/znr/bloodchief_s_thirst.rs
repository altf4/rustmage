const SMALL_CREATURE_OR_WALKER: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 64,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(SMALL_CREATURE_OR_WALKER), &[Instruction::Destroy]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        }),
        kicked_targets: Some(one(object(1 | 64))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2 | 16 | 32,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::DestroyThenControllerMaySearchExtraBasicForLand],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 1, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16548)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

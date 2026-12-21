pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10396)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

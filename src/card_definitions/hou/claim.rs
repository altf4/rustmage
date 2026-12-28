pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 2,
        }),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17434)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

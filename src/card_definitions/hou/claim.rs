pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 2,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17434)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

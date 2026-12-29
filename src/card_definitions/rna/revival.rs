pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11376)),
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

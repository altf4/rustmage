const SMALL_CREATURE_OR_WALKER: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: 1 | PLANESWALKER_KIND,
    max_mana: 2,
    ..ObjectTarget::ANY
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(SMALL_CREATURE_OR_WALKER), &[Instruction::DESTROY]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        }),
        kicked_targets: Some(one(object(1 | PLANESWALKER_KIND))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

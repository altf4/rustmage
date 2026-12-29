pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11401)),
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

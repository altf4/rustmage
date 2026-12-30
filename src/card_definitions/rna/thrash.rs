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
            ManaCost::with_symbols(0, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

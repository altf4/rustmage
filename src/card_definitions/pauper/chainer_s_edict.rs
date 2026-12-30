pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::sacrifice(
            PlayerSet::Targeted,
            SacrificeFilter::CREATURE,
            1,
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

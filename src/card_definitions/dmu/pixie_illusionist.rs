pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::SetTargetBasicLandTypeUntilCleanup],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

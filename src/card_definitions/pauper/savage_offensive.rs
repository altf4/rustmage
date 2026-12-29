pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
            Instruction::IfKicked { skip: 1 },
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

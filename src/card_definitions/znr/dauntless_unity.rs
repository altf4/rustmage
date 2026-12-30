pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 1),
            Instruction::Skip(1),
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_group(BattlefieldGroup::ATTACKERS, 2, 0)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::White; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

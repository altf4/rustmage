pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

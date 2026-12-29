pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            &[BattlefieldFilter::CREATURE],
            AmountValue::Fixed(1),
        )],
    ),
    ..CardRules::EMPTY
};

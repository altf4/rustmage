pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
            AmountValue::Fixed(4),
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group_with_exile(
            BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
            AmountValue::Fixed(1),
            Some(DamageExile::Permanents),
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group_with_exile(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(3),
            Some(DamageExile::Creatures),
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::WithoutSubtype("Elf")],
            effect: BattlefieldGroupEffect::Modify {
                power: -1,
                toughness: -1,
                amount: AmountValue::Fixed(2),
                keywords: Keywords::NONE,
            },
        }],
    ),
    ..CardRules::EMPTY
};

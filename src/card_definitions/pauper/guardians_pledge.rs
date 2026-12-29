pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Colors(1)],
            effect: BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::NONE,
            },
        }],
    ),
    ..CardRules::EMPTY
};

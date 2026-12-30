pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Blocking],
            effect: BattlefieldGroupEffect::Modify {
                power: 0,
                toughness: 3,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::NONE,
            },
        }],
    ),
    ..CardRules::EMPTY
};

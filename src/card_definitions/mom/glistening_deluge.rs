pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::CREATURES, -1, -1),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Colors(colors::WHITE | colors::GREEN)],
                effect: BattlefieldGroupEffect::Modify {
                    power: -2,
                    toughness: -2,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};

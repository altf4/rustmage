pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Kjeldoran War Cry",
                    }),
                ]),
                keywords: Keywords::NONE,
            },
        )],
    ),
    ..CardRules::EMPTY
};

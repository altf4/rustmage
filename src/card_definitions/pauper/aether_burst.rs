pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::UpToTargets(AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::graveyard(CastRelation::Any, 0),
                    name: "Aether Burst",
                }),
            ])),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};

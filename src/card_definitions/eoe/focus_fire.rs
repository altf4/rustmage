const CONTROLLED_CREATURES: CountFilter = CountFilter::controlled(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Sum(&[
                StatValue::Fixed(2),
                StatValue::CountUnion(&[
                    CONTROLLED_CREATURES,
                    CountFilter {
                        kind: 0,
                        subtype: Some("Spacecraft"),
                        ..CONTROLLED_CREATURES
                    },
                ]),
            ]),
        ))],
    ),
    ..CardRules::EMPTY
};

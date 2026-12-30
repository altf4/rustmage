pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Vampire"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};

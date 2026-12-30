pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Goblin"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::TAP
        },
        &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::ANY.with_subtype("Goblin")]),
            2,
            0,
        )],
    )],
    ..CardRules::EMPTY
};

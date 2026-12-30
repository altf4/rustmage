pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::ZERO
            },
            &[Instruction::grow_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Vampire"),
                    ..BattlefieldFilter::YOURS
                }]),
                1,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};

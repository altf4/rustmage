pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::ReturnToBattlefieldAsSkeletonWithoutAbilities],
        )
    }],
    ..CardRules::EMPTY
};

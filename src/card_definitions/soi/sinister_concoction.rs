pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            life: 1,
            sacrifice: true,
            additional: Some(AdditionalCost::mill_and_discard(1)),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        one(TargetRule::CREATURE),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

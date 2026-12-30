pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::Tap(Subject::Attached)],
    )],

    ..CardRules::EMPTY
};

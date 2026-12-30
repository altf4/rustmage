pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::tap(&[Instruction::grow(
        Subject::Attached,
        2,
        -2,
    )])],

    ..CardRules::EMPTY
};

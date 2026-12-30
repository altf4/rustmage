pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::grow(Subject::Attached, 1, 0)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    keywords: Keywords::FLASH,

    ..CardRules::EMPTY
};

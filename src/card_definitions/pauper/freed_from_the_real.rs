pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::Tap(Subject::Attached)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::Untap(Subject::Attached)],
        ),
    ],

    ..CardRules::EMPTY
};

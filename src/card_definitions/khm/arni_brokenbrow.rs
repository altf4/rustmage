pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[
                Instruction::may(1),
                Instruction::SetResolvedBaseStats {
                    subject: Subject::Source,
                    power: Some(ResolvedStatValue::GreatestOtherControlledCreaturePowerPlusOne),
                    toughness: None,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};

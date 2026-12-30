pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::BLUE)
        },
        one(TargetRule::your_permanent(0)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};

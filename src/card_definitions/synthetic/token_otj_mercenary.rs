pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 0)],
        )
    }],
    ..CardRules::EMPTY
};

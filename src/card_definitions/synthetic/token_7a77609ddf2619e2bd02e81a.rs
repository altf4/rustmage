pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Explore(Subject::Targets)],
        )
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};

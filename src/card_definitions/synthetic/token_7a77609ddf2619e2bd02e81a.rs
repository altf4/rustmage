pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Explore(Subject::Targets)],
        )
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::ControlSubtypeAny(&["Gideon"]),
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::CREATURE),
            &[Instruction::Untap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};

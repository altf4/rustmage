pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::PreventCombatDamageFromAndTo(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};

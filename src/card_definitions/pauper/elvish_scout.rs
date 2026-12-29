pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::GREEN),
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

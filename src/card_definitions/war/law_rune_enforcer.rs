pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            min_mana: 2,
            ..ObjectTarget::ANY
        })),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

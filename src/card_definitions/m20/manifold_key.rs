pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            one(TargetRule::Object(ObjectTarget {
                kinds: ARTIFACT_KIND,
                other: true,
                ..ObjectTarget::ANY
            })),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)),
            one(TargetRule::CREATURE),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};

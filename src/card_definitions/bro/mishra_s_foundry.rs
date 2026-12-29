pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Assembly-Worker"]),
                    base: Some((2, 2)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::PERMANENT,
                    predicate: &TargetPredicate::Subtype("Assembly-Worker"),
                },
                predicate: &TargetPredicate::Attacking,
            }),
            &[Instruction::grow(Subject::Targets, 2, 2)],
        ),
    ],

    ..CardRules::EMPTY
};

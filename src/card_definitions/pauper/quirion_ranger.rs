pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter {
                        subtype: Some("Forest"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[Instruction::Untap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacks,
        &[
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::ReturnToHand,
                            filter: SacrificeFilter::LAND,
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::grow(Subject::Attached, 2, 2),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};

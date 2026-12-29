pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype("Chandra"),
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::CopyCapturedActivatedAbility,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[
                        CostMatch::Subtype("Mountain"),
                        CostMatch::Color(ChoiceColor::Red),
                    ],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana_and_tap(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

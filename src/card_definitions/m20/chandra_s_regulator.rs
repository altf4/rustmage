pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype("Chandra"),
        &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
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
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

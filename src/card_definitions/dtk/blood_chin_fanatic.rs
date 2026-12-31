pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::Subtype("Warrior")],
                },
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::PLAYER),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::SacrificeCostPower),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::SacrificeCostPower),
        ],
    )],
    ..CardRules::EMPTY
};

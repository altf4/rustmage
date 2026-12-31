pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseColor,
            Instruction::PreventChosenColorSourceDamageThisTurn,
        ],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::TapPermanents(1),
                any: &[CostMatch::Color(ChoiceColor::White)],
            },
            filter: SacrificeFilter::CREATURE,
        }),
        flashback_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

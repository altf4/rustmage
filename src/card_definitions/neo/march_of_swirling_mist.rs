pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::PhaseOut(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Blue),
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

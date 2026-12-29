pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(1)),
        &[Instruction::TargetsExactlyX, Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::DiscardXCards(None),
            filter: SacrificeFilter::ANY,
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

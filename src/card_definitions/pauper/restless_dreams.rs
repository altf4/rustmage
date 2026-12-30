pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::TargetsExactlyX, Instruction::RETURN_TO_HAND],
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

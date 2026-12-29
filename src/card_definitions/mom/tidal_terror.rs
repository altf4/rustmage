pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::MayPayCosts {
            costs: &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost {
                        kind: EffectChoiceKind::TapPermanents(2),
                        filter: SacrificeFilter::OTHER_CREATURE,
                    },
                    count: 2,
                }),
                ..ResolutionCost::FREE
            }],
            skip: 1,
        },
        Instruction::cannot_be_blocked(Subject::Source),
    ])],
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Island"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};

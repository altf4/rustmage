pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: generic(1),
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT),
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(7496), 1),
        ],
    )],
    ..CardRules::EMPTY
};

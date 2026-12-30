pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_pay(
            &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost {
                        kind: EffectChoiceKind::ExileGraveyardCards(2),
                        filter: SacrificeFilter::CREATURE,
                    },
                    count: 2,
                }),
                ..ResolutionCost::FREE
            }],
            1,
        ),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};

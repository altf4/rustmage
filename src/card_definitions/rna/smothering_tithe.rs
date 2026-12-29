pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::DrawingPlayer,
                costs: &[ResolutionCost {
                    mana: generic(2),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    ..CardRules::EMPTY
};

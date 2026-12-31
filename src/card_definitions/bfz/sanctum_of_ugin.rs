pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::ColorCount(ColorCount::Exactly(0)),
                minimum: 7,
            },
            ordinal: None,
        },
        &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::CreatureColorCount(0),
                1,
            )),
        ],
    )],
    ..CardRules::EMPTY
};

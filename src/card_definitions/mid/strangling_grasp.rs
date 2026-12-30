pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::opposing_permanent(
        CREATURE_KIND | PLANESWALKER_KIND,
    ))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | PLANESWALKER_KIND,
        relation: CastRelation::Opponent,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::RememberAttachedController { skip: 2 },
            Instruction::sacrifice(
                PlayerSet::EventPlayer,
                SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};

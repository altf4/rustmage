// Direct Oracle and pinned XMage behavior; gated pending interaction validation.
const GRAVEYARD_SCALING: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::in_your_graveyard(
        CREATURE_KIND | PLANESWALKER_KIND,
    )),
    1,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(GRAVEYARD_SCALING)],
    }],
    ..CardRules::EMPTY
};

// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentMaximumHandSizeByGraveyardTypes {
                base: 7,
                minimum: 4,
            },
        ],
    }],
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(2))],
        ),
    ],
    ..CardRules::EMPTY
};

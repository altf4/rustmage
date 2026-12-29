pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[
                Instruction::may(2),
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::Draw(PlayerSet::Controller, AmountValue::SpellColors),
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Colors(CountFilter::controlled(0)),
            ))],
        },
    ],
    ..CardRules::EMPTY
};

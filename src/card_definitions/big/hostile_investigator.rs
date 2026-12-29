pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::Discarded {
                relation: CastRelation::Any,
                one_or_more: true,
            }),
            &[Instruction::create_tokens(Card(5296), 1)],
        ),
    ],
    ..CardRules::EMPTY
};

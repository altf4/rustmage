// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Incubation,
                amount: AmountValue::DamageEventAmount,
            }],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Incubation), 3)),
            ..ActivationCost::ZERO
        },
        &[Instruction::create_tokens(Card::DrakeToken, 1)],
    )],
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifePaid {
            relation: CastRelation::You,
        },
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Blood,
            amount: AmountValue::LifeEventAmount,
        }],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Blood), 4)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

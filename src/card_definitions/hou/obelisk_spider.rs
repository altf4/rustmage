// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SourceDealtCombatDamageToCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::MinusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterPlacedByYou {
                kind: CounterKind::MinusOne,
                filter: CountFilter::battlefield(CastRelation::Any, CREATURE_KIND),
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};

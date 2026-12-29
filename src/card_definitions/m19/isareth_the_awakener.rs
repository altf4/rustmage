// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayXReflexive { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::ReturnGraveyardTargetsWithCounterAndExileOnExit(CounterKind::Corpse),
            ],
        },
    ],
    ..CardRules::EMPTY
};

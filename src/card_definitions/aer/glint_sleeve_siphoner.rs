// Direct typed rules from the pinned Oracle and XMage sources.
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: ENERGY,
                amount: AmountValue::Fixed(1),
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: ENERGY,
                        amount: 2,
                    },
                    skip: 2,
                },
                Instruction::draw(1),
                Instruction::lose_life(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

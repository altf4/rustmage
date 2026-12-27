// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ProhibitSpellKindsOnNextOwnTurn {
                players: PlayerSet::Opponent,
                kinds: 4 | 8,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayManaPlusX {
                    cost: ManaCost {
                        colored: [1, 2, 0, 0, 0, 0],
                        generic: 0,
                    },
                    skip: 2,
                },
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
                Instruction::DrawScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
            ],
        },
    ],
    ..CardRules::EMPTY
};

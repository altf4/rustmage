// Direct typed rules from the pinned Oracle and XMage sources.
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: ENERGY,
                amount: AmountValue::Fixed(2),
            },
            Instruction::MayPayPlayerCounters {
                cost: PlayerCounterCost {
                    kind: ENERGY,
                    amount: 8,
                },
                skip: 2,
            },
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};

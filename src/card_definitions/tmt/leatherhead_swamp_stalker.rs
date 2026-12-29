// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Hexproof, 1)],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::MayRemoveAnySourceCounterReflexive(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::permanent(
                16 | 32,
                TargetRelation::DamagedPlayer,
            )),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};

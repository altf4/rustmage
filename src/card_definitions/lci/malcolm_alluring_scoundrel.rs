// Check the live or last chorus total after the exact discard is complete.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Chorus, 1),
            Instruction::draw(1),
            Instruction::DiscardOneRememberCard,
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Chorus),
                minimum: 4,
                skip: 1,
            },
            Instruction::CastRememberedDiscardFree,
        ],
    }],
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Quest, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Quest),
                minimum: 4,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(4)),
        one(TargetRule::CREATURE),
        &[
            Instruction::WaterbendCost(4),
            Instruction::cannot_be_blocked(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};

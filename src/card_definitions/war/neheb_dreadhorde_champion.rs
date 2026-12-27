// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DiscardAnyRememberCount(PlayerSet::Controller),
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::AddRetainedManaScaled {
                color: ChoiceColor::Red as u8,
                amount: AmountValue::MovedCount,
                retention: ManaRetention::Turn,
            },
        ],
    }],
    ..CardRules::EMPTY
};

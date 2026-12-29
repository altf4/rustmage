// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::attack_with(1, AttackerFilter::Any),
        targets: TargetPlan::NONE,
        program: &[Instruction::AddTurnRetainedManaSplitScaled {
            first: ChoiceColor::Red,
            second: ChoiceColor::Green,
            amount: AmountValue::DeclaredAttackerCount,
        }],
    }],
    ..CardRules::EMPTY
};

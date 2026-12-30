// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(1, AttackerFilter::Any),
        &[Instruction::add_turn_mana(
            ManaUnit::Split(ChoiceColor::Red, ChoiceColor::Green),
            AmountValue::DeclaredAttackerCount,
        )],
    )],
    ..CardRules::EMPTY
};

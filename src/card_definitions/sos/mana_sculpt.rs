// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterAndDelayManaIfSubtype {
            subtype: "Wizard",
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::add_mana(
            ManaUnit::Colorless,
            AmountValue::ManaSpent,
        )],
    )],
    ..CardRules::EMPTY
};

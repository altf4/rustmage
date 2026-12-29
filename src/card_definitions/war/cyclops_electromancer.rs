// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
        ))],
    }],
    ..CardRules::EMPTY
};

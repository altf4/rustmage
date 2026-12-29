// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCast,
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 1, 1, 1, 1, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};

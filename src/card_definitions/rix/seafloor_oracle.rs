// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Merfolk"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

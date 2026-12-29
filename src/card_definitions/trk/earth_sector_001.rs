// Pinned Oracle and XMage: tapped Planet, entry life, and green or blue mana.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    activated: &[ActivatedAbility::tap_for_colors::<18>()],
    ..CardRules::EMPTY
};

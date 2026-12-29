// Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    activated: &[ActivatedAbility::tap_for_colors::<3>()],
    ..CardRules::EMPTY
};

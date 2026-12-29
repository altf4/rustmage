pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    }],
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};

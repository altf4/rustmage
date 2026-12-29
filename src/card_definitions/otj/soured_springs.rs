pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1)],
    }],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK },
    >()],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
